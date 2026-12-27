"""Headless regression checks for immutable miner utility mounts.

Run with Blender background; builds in memory and never writes repository files.
"""
from pathlib import Path
import json
import struct
import sys
import tempfile
import unittest

REPO = Path.cwd()
sys.dont_write_bytecode = True
sys.path.insert(0, str(REPO / "scripts/blender"))

import bpy
from mathutils import Vector

import build as asset_build
from assembly_audit import _evaluate_parts, _point_inside
from capsule_states import audit_context as audit_capsules, saved_state_collections
from pipeline import export_glb, source_audit

JOB_PATH = REPO / "scripts/blender/jobs/mining_capsule/ship_concept_11_schuerfer.json"
GROUP_PATH = JOB_PATH.parent / "group.json"
TOLERANCE = 1e-4
MUZZLE_FORWARD = 2.6
BEAM_CLEARANCE = 20.0


class MinerUtilityMountTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.job = asset_build.load_job(JOB_PATH)
        cls.config = json.loads(GROUP_PATH.read_text())
        cls.module = asset_build.load_builder(cls.config["builder_module"], cls.config["group"])
        if "--saved-source" in sys.argv:
            bpy.ops.wm.open_mainfile(filepath=str(REPO / cls.job["source_path"]))
            cls.ctx = object.__new__(asset_build.BuildContext)
            cls.ctx.job = cls.job
            cls.ctx.asset_id = cls.job["asset_id"]
            cls.ctx.root = bpy.data.objects[f"ASSET__{cls.job['asset_id']}"]
            cls.ctx.collision_collection = bpy.data.collections[f"COLLISION__{cls.job['asset_id']}"]
            cls.ctx.lod_collections = {
                lod: bpy.data.collections[f"{lod}__{cls.job['asset_id']}"]
                for lod in ("LOD0", "LOD1", "LOD2")
            }
            cls.ctx.state_collections = saved_state_collections(cls.job["asset_id"])
            cls.ctx.hardpoints = [
                item for item in json.loads((REPO / "assets/manifest.d/mining_capsule/ship.concept.11.schuerfer.asset.json").read_text())["hardpoints"]
                if item["id"].startswith("miner_utility")
            ]
        else:
            cls.ctx = asset_build.build_one(
                cls.job, JOB_PATH, cls.config["group"], cls.module, produce=False,
            )
        cls.ctx.assembly_audit = asset_build.audit_context(cls.ctx)
        cls.ctx.capsule_state_audit = audit_capsules(cls.ctx)
        bpy.context.view_layer.update()

    def test_asset_root_is_unique_in_source_audit_and_export(self):
        if "--saved-source" in sys.argv:
            self.skipTest("Root export invariant is exercised on the productive fresh build")
        root_name = self.ctx.root.name
        common_roots = [obj for obj in self.ctx.common if obj == self.ctx.root]
        self.assertEqual(common_roots, [self.ctx.root])
        audit = source_audit(self.ctx)
        roots = [frame for frame in audit["frames"] if frame == {"name": root_name, "role": "asset_root"}]
        self.assertEqual(roots, [{"name": root_name, "role": "asset_root"}])
        self.assertEqual(len(audit["frames"]), len({(frame["name"], frame["role"]) for frame in audit["frames"]}))
        with tempfile.TemporaryDirectory(dir=REPO / "target") as directory:
            for lod in ("LOD0", "LOD1", "LOD2"):
                path = Path(directory) / f"miner-{lod}.glb"
                export_glb(self.ctx, path, lod=lod)
                payload = path.read_bytes()
                json_length = struct.unpack_from("<I", payload, 12)[0]
                document = json.loads(payload[20:20 + json_length])
                tagged_roots = [node for node in document["nodes"] if node.get("extras", {}).get("navpoint_role") == "asset_root"]
                self.assertEqual([node["name"] for node in tagged_roots], [root_name])
                scene_roots = [document["nodes"][index]["name"] for scene in document["scenes"] for index in scene["nodes"]]
                self.assertEqual(scene_roots.count(root_name), 1)
                self.assertEqual(len(scene_roots), 1)

    def test_closed_assembly_and_capsule_states(self):
        self.assertEqual(self.ctx.assembly_audit["status"], "passed", self.ctx.assembly_audit["errors"])
        self.assertEqual(self.ctx.capsule_state_audit["status"], "passed", self.ctx.capsule_state_audit["errors"])

    def test_utility_frames_rest_on_socket_surface_not_inside_parts(self):
        root_inverse = self.ctx.root.matrix_world.inverted()
        for lod in ("LOD0", "LOD1", "LOD2"):
            parts = _evaluate_parts(self.ctx.root, self.ctx.lod_collections[lod])
            for hardpoint in self.ctx.hardpoints:
                if not hardpoint["id"].startswith("miner_utility"):
                    continue
                with self.subTest(lod=lod, hardpoint=hardpoint["id"]):
                    frame = bpy.data.objects[hardpoint["id"]]
                    point = root_inverse @ frame.matrix_world.translation
                    socket_parts = [part for part in parts if f"__BAY__{hardpoint['id']}__" in part["name"]]
                    self.assertTrue(socket_parts)
                    nearest = min(
                        (part["tree"].find_nearest(point, 100.0)[3], part["name"], part["min"], part["max"])
                        for part in socket_parts
                        if part["tree"].find_nearest(point, 100.0)[0] is not None
                    )
                    self.assertLessEqual(nearest[0], TOLERANCE, f"Frame is not on socket surface: {nearest}; point={list(point)}")
                    direction = Vector((0.577, 0.369, 0.731)).normalized()
                    above_mount = point + Vector((0.0, 0.01, 0.0))
                    embedded = [part["name"] for part in socket_parts if _point_inside(part["tree"], above_mount, direction)]
                    self.assertEqual(embedded, [], "Socket geometry extends above the mount plane")

    def test_mining_muzzle_forward_ray_is_clear(self):
        for lod in ("LOD0", "LOD1", "LOD2"):
            parts = _evaluate_parts(self.ctx.root, self.ctx.lod_collections[lod])
            for hardpoint in self.ctx.hardpoints:
                if not hardpoint["id"].startswith("miner_utility"):
                    continue
                with self.subTest(lod=lod, hardpoint=hardpoint["id"]):
                    socket_parts = [part for part in parts if f"__BAY__{hardpoint['id']}__" in part["name"]]
                    hull_parts = [part for part in parts if "__HULL__" in part["name"]]
                    self.assertTrue(any(
                        socket["tree"].overlap(hull["tree"])
                        for socket in socket_parts for hull in hull_parts
                    ), "Socket has no physical contact with the recessed hull")
                    start = Vector(hardpoint["local_position"]) + Vector(hardpoint["local_direction"]) * MUZZLE_FORWARD
                    direction = Vector(hardpoint["local_direction"]).normalized()
                    hits = []
                    for part in parts:
                        hit = part["tree"].ray_cast(start, direction, BEAM_CLEARANCE)
                        if hit[0] is not None:
                            hits.append((part["name"], hit[3]))
                    self.assertEqual(hits, [], f"Mining ray intersects ship geometry: {hits}")


if __name__ == "__main__":
    arguments = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    arguments = [argument for argument in arguments if argument != "--saved-source"]
    unittest.main(argv=[sys.argv[0], *arguments], verbosity=2)
