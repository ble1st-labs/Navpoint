"""Coplanar faces of different paint flicker.  The build pulls them apart
(``separate``), the model check reports them (``zfights``)."""
from __future__ import annotations

import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree

STEP = 0.03


def clip_area(a, b):
    """Area and centre of the intersection of two 2D triangles."""
    def side(p, q, r):
        return (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])

    if side(*b) < 0:
        b = (b[0], b[2], b[1])
    polygon = list(a)
    for i in range(3):
        p, q = b[i], b[(i + 1) % 3]
        clipped = []
        for j, current in enumerate(polygon):
            previous = polygon[j - 1]
            d0, d1 = side(p, q, previous), side(p, q, current)
            if (d0 >= 0) != (d1 >= 0):
                t = d0 / (d0 - d1)
                clipped.append((previous[0] + (current[0] - previous[0]) * t,
                                previous[1] + (current[1] - previous[1]) * t))
            if d1 >= 0:
                clipped.append(current)
        polygon = clipped
        if not polygon:
            return 0.0, None
    area = abs(sum(polygon[i - 1][0] * p[1] - p[0] * polygon[i - 1][1] for i, p in enumerate(polygon))) / 2
    centre = (sum(p[0] for p in polygon) / len(polygon), sum(p[1] for p in polygon) / len(polygon))
    return area, centre


def read(collection):
    """[(vertices, normal, paint, part name)] and one BVH per part."""
    bpy.context.view_layer.update()
    depsgraph = bpy.context.evaluated_depsgraph_get()
    triangles, trees = [], {}
    for obj in collection.objects:
        evaluated = obj.evaluated_get(depsgraph)
        mesh = evaluated.to_mesh()
        mesh.calc_loop_triangles()
        matrix = obj.matrix_world
        vertices = [matrix @ v.co for v in mesh.vertices]
        faces = [list(t.vertices) for t in mesh.loop_triangles]
        name = obj.name.split("__", 1)[-1]
        for face in faces:
            points = [vertices[i] for i in face]
            normal = (points[1] - points[0]).cross(points[2] - points[0])
            if normal.length > 1e-6:
                triangles.append((points, normal.normalized(), obj.get("paint", "?"), name))
        if len(faces) >= 4 and faces:
            trees[name] = BVHTree.FromPolygons(vertices, faces)
        evaluated.to_mesh_clear()
    return triangles, trees


def hidden(point, normal, trees):
    """Whether the point just off a face lies inside another closed part."""
    start = point + normal * 0.03
    for tree in trees.values():
        location, hit_normal, _, _ = tree.ray_cast(start, normal)
        if location is not None and hit_normal.dot(normal) > 0.01:
            back, back_normal, _, _ = tree.ray_cast(start, -normal)
            if back is not None and back_normal.dot(-normal) > 0.01:
                return True
    return False


def zfights(triangles, trees):
    """{(part, part): (paint, paint, point, area, normal)} of visible overlaps."""
    planes = {}
    for index, (points, normal, _, _) in enumerate(triangles):
        key = tuple(round(c * 200) for c in normal)
        planes.setdefault(key, []).append((normal.dot(points[0]), index))
    found = {}
    for items in planes.values():
        items.sort()
        for i, (distance, a) in enumerate(items):
            pa, na, paint_a, name_a = triangles[a]
            for other, b in items[i + 1:]:
                if other - distance > 0.015:
                    break
                pb, _, paint_b, name_b = triangles[b]
                if paint_a == paint_b or (name_a, name_b) in found or (name_b, name_a) in found:
                    continue
                axis = max(range(3), key=lambda k: abs(na[k]))
                u, v = [k for k in range(3) if k != axis]
                area, centre = clip_area(tuple((p[u], p[v]) for p in pa), tuple((p[u], p[v]) for p in pb))
                if area < 0.05:
                    continue
                point = Vector((0.0, 0.0, 0.0))
                point[u], point[v] = centre
                point[axis] = (na.dot(pa[0]) - na[u] * centre[0] - na[v] * centre[1]) / na[axis]
                if not hidden(point, na, trees):
                    found[(name_a, name_b)] = (paint_a, paint_b, tuple(round(c, 1) for c in point), area, na)
    return found


def _size(obj):
    points = [Vector(corner) for corner in obj.bound_box]
    extent = [max(p[i] for p in points) - min(p[i] for p in points) for i in range(3)]
    return max(extent[0], 0.01) * max(extent[1], 0.01) * max(extent[2], 0.01)


def separate(collection, passes=8):
    """Push the flickering face of the smaller part out by ``STEP``, until
    nothing overlaps any more.  Returns the number of pairs still left."""
    for _ in range(passes):
        found = zfights(*read(collection))
        if not found:
            return 0
        parts = {obj.name.split("__", 1)[-1]: obj for obj in collection.objects}
        moved = set()
        for (name_a, name_b), (_, _, point, _, normal) in found.items():
            obj = min(parts[name_a], parts[name_b], key=_size)
            height = normal.dot(Vector(point))
            key = (obj.name, round(height, 1), tuple(round(c, 2) for c in normal))
            if key in moved:
                continue
            moved.add(key)
            for vertex in obj.data.vertices:
                if abs(normal.dot(vertex.co) - height) < 0.08:
                    vertex.co += normal * STEP
            obj.data.update()
    return len(zfights(*read(collection)))
