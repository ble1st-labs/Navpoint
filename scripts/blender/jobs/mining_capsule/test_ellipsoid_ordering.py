"""Repo-local Blender regressions for deterministic productive ellipsoids."""
from pathlib import Path
import hashlib
import json
import sys
import unittest

REPO = Path.cwd()
sys.dont_write_bytecode = True
sys.path.insert(0, str(REPO / 'scripts/blender'))
import bpy
import bmesh
import components


class EllipsoidOrderingTests(unittest.TestCase):
    def setUp(self):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.collection = bpy.data.collections.new('TEST')
        bpy.context.scene.collection.children.link(self.collection)
        self.root = components.empty('ROOT', self.collection, None, 'test', 'asset_root')

    def tearDown(self):
        bpy.ops.wm.read_factory_settings(use_empty=True)

    def make_ellipsoid(self, name):
        return components.ellipsoid(
            name, (0, 0, 0), (0.32, 0.32, 0.32), None,
            self.collection, self.root, 'test', 'DEBUG', segments=8, rings=4, role='debug',
        )

    def signature(self, obj):
        mesh = obj.data
        payload = json.dumps({
            'vertices': [tuple(vertex.co) for vertex in mesh.vertices],
            'polygons': [tuple(polygon.vertices) for polygon in mesh.polygons],
        }, separators=(',', ':')).encode()
        return hashlib.sha256(payload).hexdigest()

    def test_productive_ellipsoid_ignores_dirty_bmesh_indices(self):
        original_create = bmesh.ops.create_uvsphere

        def dirty_create(bm, **kwargs):
            result = original_create(bm, **kwargs)
            for vertex in bm.verts:
                vertex.index = -1
            return result

        bmesh.ops.create_uvsphere = dirty_create
        try:
            dirty = self.make_ellipsoid('DIRTY')
        finally:
            bmesh.ops.create_uvsphere = original_create
        clean = self.make_ellipsoid('CLEAN')
        self.assertEqual(self.signature(dirty), self.signature(clean))
        self.assertEqual(len(dirty.data.vertices), 26)
        self.assertEqual(len(dirty.data.polygons), 32)

    def test_productive_ellipsoid_is_stable_across_repeated_creation(self):
        first = self.make_ellipsoid('FIRST')
        second = self.make_ellipsoid('SECOND')
        self.assertEqual(self.signature(first), self.signature(second))

    def test_canonicalization_preserves_cyclic_face_orientation(self):
        from mathutils import Vector
        vertices = [(0, 0, 0), (1, 0, 0), (0, 1, 0)]
        ordered_vertices, faces = components.canonical_mesh_order(vertices, [(0, 1, 2)])
        self.assertEqual(faces, [(0, 2, 1)])
        self.assertEqual(ordered_vertices, [(0, 0, 0), (0, 1, 0), (1, 0, 0)])
        bm = bmesh.new()
        ordered = [bm.verts.new(vertex) for vertex in ordered_vertices]
        face = bm.faces.new([ordered[index] for index in faces[0]])
        bm.normal_update()
        self.assertEqual(face.normal, Vector((0, 0, 1)))
        bm.free()


if __name__ == '__main__':
    arguments = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    unittest.main(argv=[sys.argv[0], *arguments], verbosity=2)
