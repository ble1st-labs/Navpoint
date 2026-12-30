"""Weapons, launchers and projectiles (docs/universal-loadouts.md 4,
design.md 4.3).  Asset IDs are the weapon IDs of
crates/simulation/src/weapon_catalog.rs and, for projectiles,
``projectile.<ammunition ID>``.

    blender --background --factory-startup --python scripts/blender/v3/build_weapons.py -- --all
    ... -- --family railgun mine        # single families
    ... -- --projectiles
    ... -- --merge                      # rewrite manifest.json

``--no-previews`` skips the sheets (one image per family and size, rendered
from the exported GLBs).  Every build checks muzzles, turret elevation,
flickering faces and the triangle budgets of design.md 7.1.
"""
from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path
from types import SimpleNamespace

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "blender"))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import bpy
from mathutils import Matrix, Quaternion, Vector

import build_ships as ships
import components
import flicker
from weapons import fixed, launchers, projectiles, rotating
from weapons.kit import LODS, MOUNT, PITCH, YAW, Weapon

GENERATOR = "scripts/blender/v3/build_weapons.py"
MANIFESTS = ROOT / "assets" / "manifest.d" / "v3_weapons"
PITCH_LIMITS = (0.0, 1.0)  # radians, crates/game/src/weapon_assets.rs
BUDGETS = {"LOD0": (250, 900), "LOD1": (100, 400), "LOD2": (20, 150)}

PULSE = ("base", "rapid", "breaker", "long")
CANNON = ("base", "storm", "precision", "ap")
MINING = ("base", "blast", "fine", "wide")

# weapon group: (builder, variants, sizes, mount)
FAMILIES = {
    "pulse_laser": (fixed.fixed_pulse, PULSE, "sml", "fixed"),
    "pulse_turret": (rotating.turret_pulse, PULSE, "sml", "turret"),
    "heavy_laser": (fixed.heavy_laser, ("base", "lance", "cutter", "overload"), "sml", "fixed"),
    "autocannon": (fixed.autocannon, CANNON, "sml", "fixed"),
    "autocannon_turret": (rotating.autocannon, CANNON, "sml", "turret"),
    "railgun": (fixed.rail, ("base", "heavy", "penetrator", "fastload"), "sml", "fixed"),
    "swarm": (launchers.swarm, ("base", "hunter", "area", "dense"), "sm", "launcher"),
    "missile": (launchers.missile, ("base", "tracker", "breaker", "hardened"), "sml", "launcher"),
    "torpedo": (launchers.torpedo, ("base", "siege", "emp", "light"), "l", "launcher"),
    "mine": (launchers.mine, ("base", "proximity", "lure", "sticky"), "sml", "launcher"),
    "point_defense": (rotating.point_defense, ("base", "laser", "flak", "close"), "sml", "turret"),
    "defense_pulse": (rotating.defense_pulse, ("base", "sentry", "bulwark", "stunner"), "sml", "turret"),
    "mining_beam": (fixed.mining, MINING, "sml", "fixed"),
    "mining_beam_turret": (rotating.mining, MINING, "sml", "turret"),
    # Only stations carry these: turret forms of two fixed weapons.
    "heavy_laser_turret": (rotating.heavy_laser_turret, ("base",), "l", "turret"),
    "railgun_turret": (rotating.rail_turret, ("base",), "l", "turret"),
}
STATION_TURRETS = ("heavy_laser_turret", "railgun_turret")


# --------------------------------------------------------------------- geometry
def triangles_of(objects):
    total = 0
    for obj in objects:
        obj.data.calc_loop_triangles()
        total += len(obj.data.loop_triangles)
    return total


def remove(objects):
    for obj in objects:
        mesh = obj.data
        bpy.data.objects.remove(obj)
        bpy.data.meshes.remove(mesh)


def groups_of(s: Weapon):
    return [g for g in (MOUNT, YAW, PITCH) if g in s.pivots]


def part_objects(s: Weapon, lod):
    return [obj for group in groups_of(s) if f"{lod}__{group}" in s.collections
            for obj in s.collections[f"{lod}__{group}"].objects]


def thin_out(s: Weapon, lod):
    """Seen from far away the smallest parts are less than a pixel: drop them
    until the triangle budget of ``lod`` holds."""
    def surface(obj):
        points = [v.co for v in obj.data.vertices]
        x, y, z = (max(p[i] for p in points) - min(p[i] for p in points) for i in range(3))
        return x * y + y * z + z * x

    def count(obj):
        return sum(len(p.vertices) - 2 for p in obj.data.polygons)

    parts = sorted(part_objects(s, lod), key=surface)
    total = sum(count(obj) for obj in parts)
    while total > BUDGETS[lod][1] and len(parts) > 1:
        obj = parts.pop(0)
        total -= count(obj)
        bpy.data.objects.remove(obj)


def empties(s: Weapon, backwards):
    """Mount > PIVOT_YAW > PIVOT_PITCH and the muzzles; returns the nodes by
    group name and the whole list."""
    collection = bpy.data.collections.new("NODES")
    bpy.context.scene.collection.children.link(collection)
    nodes, parent, origin = {}, s.root, Vector((0.0, 0.0, 0.0))
    for group in groups_of(s):
        node = components.empty(group, collection, parent, s.asset_id, "pivot", location=s.pivots[group] - origin)
        nodes[group] = node
        parent, origin = node, s.pivots[group]
    listed = list(nodes.values())
    for index, at in enumerate(s.muzzles):
        node = components.empty(f"MUZZLE_{s.asset_id}_{index}", collection, parent, s.asset_id, "muzzle",
                                location=at - origin)
        if backwards:  # its -Z points aft
            node.rotation_quaternion = Quaternion((0.0, 1.0, 0.0), math.pi)
        listed.append(node)
    return nodes, listed


def check(s: Weapon, mount, lods):
    """Findings as text; empty when the model is fine."""
    problems = []
    for lod, data in lods.items():
        low, high = BUDGETS[lod]
        if not low <= data["triangles"] <= high:
            problems.append(f"{lod} {data['triangles']} triangles, budget {low}-{high}")
    if not s.muzzles:
        problems.append("no muzzle")
    front = lods["LOD0"]["bounds"]
    for at in s.muzzles:
        if not all(front["min"][i] - 0.3 <= at[i] <= front["max"][i] + 0.3 for i in range(3)):
            problems.append(f"muzzle {tuple(round(c, 2) for c in at)} outside the model")
    if PITCH not in s.pivots:
        return problems
    pivot = s.pivots[PITCH]
    deck = 0.0
    for angle in (PITCH_LIMITS[1] / 2, PITCH_LIMITS[1]):
        turn = Matrix.Rotation(angle, 3, "X")
        for obj in part_objects(s, "LOD0"):
            if obj.users_collection[0].name != f"LOD0__{PITCH}":
                continue
            lowest = min((pivot + turn @ (v.co - pivot)).y for v in obj.data.vertices)
            if lowest < deck:
                problems.append(f"{obj.name} reaches y={lowest:.2f} below the deck at pitch {angle}")
                break
    return problems


def sha(path):
    return ships.sha256(path)


def rel(path):
    return path.relative_to(ROOT).as_posix()


def vec(value):
    return [round(c, 4) for c in value]


def build(asset_id, variant, shape, group, mount, extra):
    """One model: LOD0-2, collision box, source and manifest fragment."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = Weapon(asset_id, variant)
    for lod in LODS:
        s.lod = lod
        s.group = MOUNT
        shape(s)
    thin_out(s, "LOD2")
    findings = []
    for lod in ("LOD0", "LOD1"):
        left = flicker.separate(SimpleNamespace(objects=part_objects(s, lod)))
        if left:
            findings.append(f"{lod}: {left} flickering pairs")

    points = [v.co.copy() for obj in part_objects(s, "LOD0") for v in obj.data.vertices]
    low = [min(p[i] for p in points) for i in range(3)]
    high = [max(p[i] for p in points) for i in range(3)]
    s.collision([(tuple((a + b) / 2 for a, b in zip(low, high)), tuple(b - a for a, b in zip(low, high)))])

    nodes, listed = empties(s, backwards=extra.get("family") == "mine")
    for lod in LODS:
        for name, node in nodes.items():
            key = f"{lod}__{name}"
            if key not in s.collections:
                continue
            for obj in s.collections[key].objects:
                obj.parent = node
                obj.matrix_parent_inverse = Matrix.Translation(-s.pivots[name])

    folder = ROOT / "assets"
    source = folder / "blender" / group / f"{asset_id}.blend"
    source.parent.mkdir(parents=True, exist_ok=True)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(source), check_existing=False, compress=True)

    outputs, lods = [], {}
    for lod in LODS:
        derived = []
        box_low, box_high = [1e9] * 3, [-1e9] * 3
        for name in groups_of(s):
            key = f"{lod}__{name}"
            if key not in s.collections or not len(s.collections[key].objects):
                continue
            made = ships.derive(s, key)
            for obj in made:
                for vertex in obj.data.vertices:
                    for i in range(3):
                        box_low[i] = min(box_low[i], vertex.co[i])
                        box_high[i] = max(box_high[i], vertex.co[i])
                if name in nodes:
                    obj.data.transform(Matrix.Translation(-s.pivots[name]))
                    obj.parent = nodes[name]
            derived += made
        lods[lod] = {"triangles": triangles_of(derived),
                     "materials": sorted({o.data.materials[0].name for o in derived}),
                     "bounds": {"min": vec(box_low), "max": vec(box_high)}}
        path = folder / "runtime" / group / f"{asset_id}.{lod.lower()}.glb"
        ships.export(s, listed + derived, path)
        outputs.append(path)
        remove(derived)
    path = folder / "runtime" / group / f"{asset_id}_collision.glb"
    ships.export(s, list(s.collections["COLLISION"].objects), path, collision=True)
    outputs.append(path)

    if mount != "projectile":
        findings += check(s, mount, lods)
    for finding in findings:
        print(f"CHECK {asset_id}: {finding}")

    manifest = {
        "asset_id": asset_id,
        "category": "projectile" if mount == "projectile" else "weapon",
        "status": "graybox",
        "design": "v3",
        "generator": GENERATOR,
        "source": {"path": rel(source), "sha256": sha(source)},
        "simulation_refs": extra.pop("refs"),
        **extra,
        "license": {"status": "project_internal_original_procedural", "third_party_assets": []},
        "lods": lods,
        "outputs": [{"path": rel(p), "bytes": p.stat().st_size, "sha256": sha(p)} for p in outputs],
        "previews": [],
        "verification": {"viewer": "not_checked", "device": "not_checked"},
    }
    if mount != "projectile":
        manifest["mount"] = mount
        manifest["pivots"] = [
            {"name": name, "position": vec(s.pivots[name]),
             **({"axis": "+Y", "limits_rad": [-3.1416, 3.1416], "rest": 0.0} if name == YAW else {}),
             **({"axis": "+X", "limits_rad": list(PITCH_LIMITS), "rest": 0.0} if name == PITCH else {})}
            for name in groups_of(s)]
        manifest["muzzles"] = [
            {"name": f"MUZZLE_{asset_id}_{i}", "position": vec(at),
             "direction": "+Z" if extra.get("family") == "mine" else "-Z"}
            for i, at in enumerate(s.muzzles)]
    return manifest


# ---------------------------------------------------------------------- previews
def render_sheet(files, path, pose=None, cell_pixels=300):
    """Render the exported GLBs side by side, left to right as listed."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    groups = []
    for file in files:
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(file))
        groups.append([o for o in bpy.data.objects if o not in before])
    if pose:
        pose(groups)
    bpy.context.view_layer.update()
    # The importer turns +Y up / -Z forward into +Z up / +Y forward.
    view = Vector((-0.85, 0.75, 0.62)).normalized()
    right = (-view).cross(Vector((0.0, 0.0, 1.0))).normalized()
    up = right.cross(-view).normalized()
    spans = []
    for group in groups:
        corners = [o.matrix_world @ Vector(c) for o in group if o.type == "MESH" for c in o.bound_box]
        spans.append(([p.dot(right) for p in corners], [p.dot(up) for p in corners], corners))
    cell = max(max(x) - min(x) for x, _, _ in spans) * 1.08
    tall = max(max(y) - min(y) for _, y, _ in spans) * 1.14
    for index, (group, (across, high, corners)) in enumerate(zip(groups, spans)):
        shift = right * (index * cell - (max(across) + min(across)) / 2) - up * ((max(high) + min(high)) / 2)
        for obj in group:
            if obj.parent is None:
                obj.location += shift
    width, height = cell * len(groups), tall
    camera_data = bpy.data.cameras.new("cam")
    camera_data.type = "ORTHO"
    camera_data.ortho_scale = max(width, height)
    camera_data.clip_end = 1000
    camera = bpy.data.objects.new("cam", camera_data)
    scene.collection.objects.link(camera)
    scene.camera = camera
    centre = right * (width - cell) / 2
    camera.matrix_world = Matrix.Translation(centre + view * 100) @ Matrix((right, up, view)).transposed().to_4x4()
    for direction, energy, color in (((-0.4, 0.5, 1.0), 3.2, (1.0, 0.95, 0.86)),
                                     ((-1.0, -0.3, 0.2), 1.6, (0.62, 0.74, 1.0)),
                                     ((0.7, 0.8, 0.1), 1.2, (0.8, 0.85, 1.0))):
        light = bpy.data.lights.new("sun", "SUN")
        light.energy, light.color = energy, color
        lamp = bpy.data.objects.new("sun", light)
        scene.collection.objects.link(lamp)
        lamp.rotation_euler = Vector(direction).normalized().to_track_quat("Z", "Y").to_euler()
    world = bpy.data.worlds.new("preview")
    world.use_nodes = True
    background = world.node_tree.nodes["Background"]
    background.inputs["Color"].default_value = components.rgba("#1B2433")
    background.inputs["Strength"].default_value = 1.0
    scene.world = world
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 12
    scene.cycles.use_denoising = bool(getattr(bpy.app.build_options, "openimagedenoise", False))
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 4
    pixels = cell_pixels * len(groups)  # one cell per model
    scene.render.resolution_x = pixels
    scene.render.resolution_y = max(200, int(pixels * height / width))
    scene.view_settings.view_transform = "Standard"
    path.parent.mkdir(parents=True, exist_ok=True)
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def finish(manifests, group, sheet, previews):
    """Render the sheet shared by these models and write their fragments."""
    path = ROOT / "assets" / "previews" / group / f"{sheet}.png"
    if previews:
        render_sheet([ROOT / "assets/runtime" / group / f"{m['asset_id']}.lod0.glb" for m in manifests], path)
    MANIFESTS.mkdir(parents=True, exist_ok=True)
    for manifest in manifests:
        if path.exists():
            manifest["previews"] = [{"path": rel(path), "sha256": sha(path),
                                     "column": [m["asset_id"] for m in manifests].index(manifest["asset_id"])}]
        target = MANIFESTS / f"{manifest['asset_id']}.asset.json"
        target.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def build_family(family, previews):
    shape, variants, sizes, mount = FAMILIES[family]
    for size in sizes:
        manifests = []
        for index, variant in enumerate(variants):
            asset_id = f"weapon.{family}.{variant}.{size}"
            ref = ("crates/game/src/station_turrets.rs" if family in STATION_TURRETS
                   else f"crates/simulation/src/weapon_catalog.rs:{asset_id}")
            extra = {"family": family, "variant": variant, "size": size, "refs": [ref]}
            manifests.append(build(asset_id, index, lambda s: shape(s, size), "weapons", mount, extra))
            print("NPW", asset_id, {lod: manifests[-1]["lods"][lod]["triangles"] for lod in LODS})
        finish(manifests, "weapons", f"weapon.{family}.{size}", previews)


def build_projectiles(previews):
    for sheet, ammo_ids in projectiles.SHEETS.items():
        manifests = []
        for ammo in ammo_ids:
            shape, variant = projectiles.PROJECTILES[ammo]
            asset_id = f"projectile.{ammo}"
            extra = {"ammunition": ammo, "refs": [f"crates/simulation/src/weapons.rs:{ammo}"]}
            manifests.append(build(asset_id, variant, shape, "projectiles", "projectile", extra))
            print("NPW", asset_id, {lod: manifests[-1]["lods"][lod]["triangles"] for lod in LODS})
        finish(manifests, "projectiles", f"projectile.{sheet}", previews)


def merge():
    assets = [json.loads(p.read_text(encoding="utf-8")) for p in sorted(MANIFESTS.glob("*.asset.json"))]
    trim = {"asset_id": "material.v3.trim_basecolor", "path": rel(ships.TRIM_PATH), "sha256": sha(ships.TRIM_PATH),
            "generator": ships.GENERATOR, "license": "project_internal_original_procedural",
            "note": "Also embedded in every weapon and projectile GLB."}
    data = {"schema_version": 1, "group": "v3_weapons", "generator": GENERATOR,
            "asset_ids": [a["asset_id"] for a in assets], "textures": [trim], "assets": assets}
    (MANIFESTS / "manifest.json").write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--family", nargs="+", choices=list(FAMILIES), default=[])
    parser.add_argument("--all", action="store_true", help="every weapon and projectile, then merge")
    parser.add_argument("--projectiles", action="store_true")
    parser.add_argument("--merge", action="store_true")
    parser.add_argument("--no-previews", action="store_true")
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:])
    for name in (FAMILIES if args.all else args.family):
        build_family(name, not args.no_previews)
    if args.projectiles or args.all:
        build_projectiles(not args.no_previews)
    if args.merge or args.all:
        merge()
