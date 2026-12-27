"""Focused regression for centered Point Defense 1 S barrel and optic."""
from pathlib import Path
import json
import sys
import unittest

REPO = Path.cwd()
sys.dont_write_bytecode = True
sys.path.insert(0, str(REPO / "scripts/blender"))

import bpy
import build as asset_build

JOB_PATH = REPO / "scripts/blender/jobs/weapons/weapon_point_defense_1_s.json"
TOLERANCE = 1e-5


class PointDefenseSmallCenteringTests(unittest.TestCase):
    def test_single_emitter_and_optic_are_centered_and_separated(self):
        job = asset_build.load_job(JOB_PATH)
        config = json.loads((JOB_PATH.parent / "group.json").read_text())
        module = asset_build.load_builder(config["builder_module"], config["group"])
        ctx = asset_build.build_one(job, JOB_PATH, config["group"], module, produce=False)
        pitch = bpy.data.objects["PIVOT_PITCH"]
        pitch_inverse = pitch.matrix_world.inverted()
        muzzle = job["validation"]["muzzles"][0]
        self.assertAlmostEqual(muzzle["local_position"][0], 0.0, delta=TOLERANCE)
        for lod in ("LOD0", "LOD1", "LOD2"):
            with self.subTest(lod=lod):
                centers = {}
                for suffix in (
                    "EMITTER_0__StubBarrel", "EMITTER_0__FlashCollar", "RADAR__Ball", "RADAR__Lens",
                ):
                    obj = next(obj for obj in ctx.lod_collections[lod].objects if obj.name.endswith(suffix))
                    center = pitch_inverse @ obj.matrix_world.translation
                    # Component vertices carry the authored center; object origins stay at the parent origin.
                    points = [pitch_inverse @ (obj.matrix_world @ vertex.co) for vertex in obj.data.vertices]
                    center = tuple(sum(point[axis] for point in points) / len(points) for axis in range(3))
                    centers[suffix] = center
                    self.assertAlmostEqual(center[0], 0.0, delta=TOLERANCE, msg=suffix)
                if "EMITTER_0__Core" in {obj.name.split("__", 2)[-1] for obj in ctx.lod_collections[lod].objects}:
                    core = next(obj for obj in ctx.lod_collections[lod].objects if obj.name.endswith("EMITTER_0__Core"))
                    points = [pitch_inverse @ (core.matrix_world @ vertex.co) for vertex in core.data.vertices]
                    center_x = sum(point.x for point in points) / len(points)
                    self.assertAlmostEqual(center_x, 0.0, delta=TOLERANCE)
                barrel = centers["EMITTER_0__StubBarrel"]
                optic = centers["RADAR__Ball"]
                barrel_depth = abs(muzzle["local_position"][2]) * 0.78
                barrel_min_z = barrel[2] - barrel_depth / 2.0
                barrel_max_z = barrel[2] + barrel_depth / 2.0
                nearest_z = min(max(optic[2], barrel_min_z), barrel_max_z)
                distance_squared = (optic[1] - barrel[1]) ** 2 + (optic[2] - nearest_z) ** 2
                self.assertGreaterEqual(distance_squared ** 0.5, 0.16 + 0.36, "Optic intersects the centered barrel")


if __name__ == "__main__":
    arguments = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    unittest.main(argv=[sys.argv[0], *arguments], verbosity=2)
