//! Bauplan: in welcher Reihenfolge aus den Netzen eines fertigen Modells ein
//! Schiff oder eine Station entsteht (`docs/station-design.md` §11.8).  Reine
//! Funktionen ohne Bevy-Welt; die Darstellung liegt in `build_view`, die
//! Drohnen in `build_crew`.
//!
//! Reihenfolge: Kiel, Spanten, innere Teile, Außenhaut (in Scheiben längs der
//! längsten Achse), Aufbauten, Triebwerke und Kleinteile.  Kiel und Spanten
//! sind Baugerüst und verschwinden, wenn die Haut darüber steht; am Ende
//! bleiben genau die Dreiecke des fertigen Modells.

use std::collections::{HashMap, HashSet};

use bevy::math::{IVec3, Vec2, Vec3};

/// One corner of a mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub color: [f32; 4],
}

impl Vertex {
    pub(crate) fn lerp(self, other: Self, share: f32) -> Self {
        Self {
            position: self.position.lerp(other.position, share),
            normal: self.normal.lerp(other.normal, share).normalize_or_zero(),
            uv: self.uv.lerp(other.uv, share),
            color: core::array::from_fn(|i| {
                self.color[i] + (other.color[i] - self.color[i]) * share
            }),
        }
    }
}

/// One visible mesh of the finished model, in the frame of the product.
#[derive(Debug, Clone, Default)]
pub(crate) struct Source {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<[u32; 3]>,
    /// Window or engine glow: switched on last.
    pub finishing: bool,
}

/// The source index of the scaffold pieces.
pub(crate) const SCAFFOLD: usize = usize::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Stage {
    Keel,
    Frames,
    Inner,
    Skin,
    Upper,
    Details,
}

/// Stages with their share of the work and their most steps.
const STAGES: [(Stage, f32, usize); 6] = [
    (Stage::Keel, 0.08, 4),
    (Stage::Frames, 0.13, 8),
    (Stage::Inner, 0.07, 4),
    (Stage::Skin, 0.42, 20),
    (Stage::Upper, 0.20, 10),
    (Stage::Details, 0.10, 6),
];

/// One beat of work: what appears together.
#[derive(Debug, Clone)]
pub(crate) struct Step {
    pub stage: Stage,
    /// Start and length, as shares of the work.
    pub at: f32,
    pub slot: f32,
    /// Points over the surface of what appears now.
    pub points: Vec<Vec3>,
}

/// One mesh which appears with a step.
#[derive(Debug, Clone)]
pub(crate) struct Piece {
    pub step: usize,
    /// Scaffold is taken down when this step ends.
    pub until: Option<usize>,
    /// Index into the sources, or [`SCAFFOLD`].
    pub source: usize,
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<[u32; 3]>,
}

/// Points over the surface of what has been built, to ask how far it reaches in
/// one direction.
#[derive(Debug, Clone, Default)]
pub(crate) struct Heights {
    cell: f32,
    /// The sides which are asked for.
    faces: Vec<Face>,
    /// Per axis and sign: the most `sign * p[axis]` per cell of the two other
    /// axes.
    maps: [HashMap<(i32, i32), f32>; 6],
}

/// A direction out of the product: axis (0 = x, 1 = y) and sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Face {
    pub axis: usize,
    pub positive: bool,
}

impl Face {
    pub(crate) const TOP: Self = Self::new(1, true);
    pub(crate) const BOTTOM: Self = Self::new(1, false);

    pub(crate) const fn new(axis: usize, positive: bool) -> Self {
        Self { axis, positive }
    }

    pub(crate) fn sign(self) -> f32 {
        if self.positive { 1.0 } else { -1.0 }
    }

    fn map(self) -> usize {
        self.axis * 2 + usize::from(self.positive)
    }

    /// The two axes along the face.
    pub(crate) fn tangents(self) -> [usize; 2] {
        match self.axis {
            0 => [1, 2],
            1 => [0, 2],
            _ => [0, 1],
        }
    }
}

impl Heights {
    pub(crate) fn new(cell: f32, faces: impl IntoIterator<Item = Face>) -> Self {
        let mut wanted: Vec<Face> = Vec::new();
        for face in faces {
            if !wanted.contains(&face) {
                wanted.push(face);
            }
        }
        Self {
            cell,
            faces: wanted,
            maps: Default::default(),
        }
    }

    pub(crate) fn add(&mut self, point: Vec3) {
        for &face in &self.faces {
            let [a, b] = face.tangents();
            let key = (
                (point[a] / self.cell).floor() as i32,
                (point[b] / self.cell).floor() as i32,
            );
            let height = face.sign() * point[face.axis];
            self.maps[face.map()]
                .entry(key)
                .and_modify(|h| *h = h.max(height))
                .or_insert(height);
        }
    }

    /// The furthest point towards `face` within `reach` of `at` along the face,
    /// measured along the face's normal.
    pub(crate) fn height(&self, face: Face, at: Vec3, reach: f32) -> Option<f32> {
        let [a, b] = face.tangents();
        let cell = |v: f32| (v / self.cell).floor() as i32;
        let map = &self.maps[face.map()];
        let mut found: Option<f32> = None;
        for i in cell(at[a] - reach)..=cell(at[a] + reach) {
            for j in cell(at[b] - reach)..=cell(at[b] + reach) {
                if let Some(&h) = map.get(&(i, j)) {
                    found = Some(found.map_or(h, |f| f.max(h)));
                }
            }
        }
        found
    }
}

/// The whole building plan of one model.
#[derive(Debug, Clone)]
pub(crate) struct Plan {
    pub steps: Vec<Step>,
    pub pieces: Vec<Piece>,
    /// The box around the model and its scaffold.
    pub low: Vec3,
    pub high: Vec3,
    /// The long axis (`0` or `2`) the model grows along.
    pub axis: usize,
    /// About how far the points of the steps are apart.
    pub spacing: f32,
    /// Bodies which touch nothing built before them.
    #[cfg(test)]
    pub floating: usize,
}

/// A separate body of one mesh.
struct Body {
    source: usize,
    triangles: Vec<[u32; 3]>,
    low: Vec3,
    high: Vec3,
    area: f32,
}

impl Body {
    fn centre(&self) -> Vec3 {
        (self.low + self.high) * 0.5
    }
}

fn root(parents: &mut [usize], mut node: usize) -> usize {
    while parents[node] != node {
        parents[node] = parents[parents[node]];
        node = parents[node];
    }
    node
}

/// The separate bodies of a mesh: triangles which share a corner position.
fn bodies(source: &Source, index: usize) -> Vec<Body> {
    let mut welded = HashMap::new();
    let ids: Vec<usize> = source
        .vertices
        .iter()
        .map(|v| {
            let next = welded.len();
            *welded
                .entry((v.position * 500.0).round().as_ivec3())
                .or_insert(next)
        })
        .collect();
    let mut parents: Vec<usize> = (0..welded.len()).collect();
    for triangle in &source.triangles {
        for &corner in &triangle[1..] {
            let a = root(&mut parents, ids[triangle[0] as usize]);
            let b = root(&mut parents, ids[corner as usize]);
            parents[a] = b;
        }
    }
    let mut found: Vec<Body> = Vec::new();
    let mut of: HashMap<usize, usize> = HashMap::new();
    for &triangle in &source.triangles {
        let key = root(&mut parents, ids[triangle[0] as usize]);
        let at = *of.entry(key).or_insert_with(|| {
            found.push(Body {
                source: index,
                triangles: Vec::new(),
                low: Vec3::INFINITY,
                high: Vec3::NEG_INFINITY,
                area: 0.0,
            });
            found.len() - 1
        });
        let body = &mut found[at];
        let [a, b, c] = triangle.map(|i| source.vertices[i as usize].position);
        body.low = body.low.min(a).min(b).min(c);
        body.high = body.high.max(a).max(b).max(c);
        body.area += (b - a).cross(c - a).length() * 0.5;
        body.triangles.push(triangle);
    }
    found
}

/// Points over a triangle, at most about `spacing` apart.
fn sample(a: Vec3, b: Vec3, c: Vec3, spacing: f32, mut take: impl FnMut(Vec3)) {
    // Sweep from the corner across the shortest side towards that side.
    let sides = [b.distance(c), c.distance(a), a.distance(b)];
    let short = (0..3).min_by(|&i, &j| sides[i].total_cmp(&sides[j]));
    let [a, b, c] = match short {
        Some(1) => [b, c, a],
        Some(2) => [c, a, b],
        _ => [a, b, c],
    };
    let rows = (a.distance(b).max(a.distance(c)) / spacing).ceil().max(1.0);
    for row in 0..=rows as u32 {
        let share = row as f32 / rows;
        let from = a.lerp(b, share);
        let to = a.lerp(c, share);
        let count = (from.distance(to) / spacing).ceil().max(1.0);
        for i in 0..=count as u32 {
            take(from.lerp(to, i as f32 / count));
        }
    }
}

/// What has been built, as cells of the size of the touching distance.
struct Built {
    cell: f32,
    cells: HashSet<IVec3>,
}

impl Built {
    fn key(&self, point: Vec3) -> IVec3 {
        (point / self.cell).floor().as_ivec3()
    }

    fn add(&mut self, points: &[Vec3]) {
        for &point in points {
            let key = self.key(point);
            self.cells.insert(key);
        }
    }

    fn touches(&self, points: &[Vec3]) -> bool {
        points.iter().any(|&point| {
            let key = self.key(point);
            (-1..=1).any(|x| {
                (-1..=1)
                    .any(|y| (-1..=1).any(|z| self.cells.contains(&(key + IVec3::new(x, y, z)))))
            })
        })
    }
}

/// Cut a polygon at the plane `axis = at` and keep the side `sign * (p - at) <= 0`.
fn clip(polygon: &[Vertex], axis: usize, at: f32, sign: f32) -> Vec<Vertex> {
    let mut out = Vec::with_capacity(polygon.len() + 1);
    for (index, &b) in polygon.iter().enumerate() {
        let a = polygon[(index + polygon.len() - 1) % polygon.len()];
        let (da, db) = (
            sign * (a.position[axis] - at),
            sign * (b.position[axis] - at),
        );
        if (da <= 0.0) != (db <= 0.0) {
            out.push(a.lerp(b, da / (da - db)));
        }
        if db <= 0.0 {
            out.push(b);
        }
    }
    out
}

/// A mesh being collected.
#[derive(Default)]
struct Chunk {
    vertices: Vec<Vertex>,
    triangles: Vec<[u32; 3]>,
}

impl Chunk {
    fn fan(&mut self, polygon: &[Vertex]) {
        if polygon.len() < 3 {
            return;
        }
        let first = self.vertices.len() as u32;
        self.vertices.extend_from_slice(polygon);
        for i in 1..polygon.len() as u32 - 1 {
            self.triangles.push([first, first + i, first + i + 1]);
        }
    }

    /// Take over a whole body.
    fn body(&mut self, source: &Source, body: &Body) {
        let mut map = HashMap::new();
        for triangle in &body.triangles {
            let corners = triangle.map(|corner| {
                *map.entry(corner).or_insert_with(|| {
                    self.vertices.push(source.vertices[corner as usize]);
                    (self.vertices.len() - 1) as u32
                })
            });
            self.triangles.push(corners);
        }
    }

    /// A square beam from `a` to `b`.
    fn beam(&mut self, a: Vec3, b: Vec3, thickness: f32) {
        let along = (b - a).normalize_or_zero();
        if along == Vec3::ZERO {
            return;
        }
        let side = along.any_orthonormal_vector() * thickness * 0.5;
        let up = along.cross(side);
        let ring = [side + up, -side + up, -side - up, side - up];
        let cap = along * thickness * 0.5;
        let corners: [Vec3; 8] = core::array::from_fn(|i| {
            let end = if i < 4 { a - cap } else { b + cap };
            end + ring[i % 4]
        });
        let mut face = |ids: [usize; 4]| {
            let [p, q, r, _] = ids.map(|i| corners[i]);
            let normal = (q - p).cross(r - p).normalize_or_zero();
            let outwards = (p + r) / 2.0 - (a + b) / 2.0;
            let (ids, normal) = if normal.dot(outwards) < 0.0 {
                ([ids[3], ids[2], ids[1], ids[0]], -normal)
            } else {
                (ids, normal)
            };
            let quad = ids.map(|i| Vertex {
                position: corners[i],
                normal,
                uv: Vec2::ZERO,
                color: [1.0; 4],
            });
            self.fan(&quad);
        };
        face([0, 1, 2, 3]);
        face([4, 5, 6, 7]);
        for i in 0..4 {
            face([i, (i + 1) % 4, (i + 1) % 4 + 4, i + 4]);
        }
    }

    fn samples(&self, spacing: f32) -> Vec<Vec3> {
        let mut points = Vec::new();
        for triangle in &self.triangles {
            let [a, b, c] = triangle.map(|i| self.vertices[i as usize].position);
            sample(a, b, c, spacing, |p| points.push(p));
        }
        points
    }
}

/// Convex hull of points in the plane, counter-clockwise.
fn hull2(mut points: Vec<Vec2>) -> Vec<Vec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup_by(|a, b| a.distance_squared(*b) < 1e-6);
    if points.len() < 3 {
        return points;
    }
    let turn = |o: Vec2, a: Vec2, b: Vec2| (a - o).perp_dot(b - o);
    let mut hull: Vec<Vec2> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        for i in 0..points.len() {
            let p = points[if pass == 0 { i } else { points.len() - 1 - i }];
            while hull.len() >= start + 2
                && turn(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0
            {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    hull
}

/// Keep the corners of `polygon` which are at least `apart` from the one before.
fn thin(polygon: Vec<Vec2>, apart: f32) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::new();
    for p in polygon {
        if out.last().is_none_or(|q| q.distance(p) >= apart) {
            out.push(p);
        }
    }
    out
}

/// One cut of the model across its long axis.
struct Slab {
    low: f32,
    high: f32,
    /// Skin of this cut, per source.
    chunks: Vec<Chunk>,
    /// Outline across the long axis, around the middle of the cut.
    outline: Vec<Vec2>,
    centre: Option<Vec3>,
}

/// Cross coordinates of a point for the long axis `axis` (`0` or `2`).
fn across(point: Vec3, axis: usize) -> Vec2 {
    if axis == 2 {
        Vec2::new(point.x, point.y)
    } else {
        Vec2::new(point.z, point.y)
    }
}

fn placed(flat: Vec2, along: f32, axis: usize) -> Vec3 {
    if axis == 2 {
        Vec3::new(flat.x, flat.y, along)
    } else {
        Vec3::new(along, flat.y, flat.x)
    }
}

/// A step before the times are dealt out.
struct Draft {
    stage: Stage,
    /// Chunks with their source.
    chunks: Vec<(usize, Chunk)>,
}

/// Cut `list` into at most `most` runs of about equal length.
fn runs<T>(list: Vec<T>, most: usize) -> Vec<Vec<T>> {
    let count = list.len();
    let used = count.min(most);
    let mut list = list.into_iter();
    (0..used)
        .map(|step| {
            let take = (step + 1) * count / used - step * count / used;
            list.by_ref().take(take).collect()
        })
        .collect()
}

/// Order `waiting` so that every body touches what stands before it.  Bodies
/// which touch nothing come when nothing else is left.
fn grow(
    sources: &[Source],
    bodies: &[Body],
    mut waiting: Vec<(usize, Vec<Vec3>)>,
    built: &mut Built,
    rank: impl Fn(Vec3) -> f32,
    floating: &mut usize,
) -> Vec<usize> {
    debug_assert!(!sources.is_empty());
    waiting.sort_by(|a, b| rank(bodies[a.0].centre()).total_cmp(&rank(bodies[b.0].centre())));
    let mut order = Vec::new();
    while !waiting.is_empty() {
        let (mut wave, mut rest): (Vec<_>, Vec<_>) = waiting
            .into_iter()
            .partition(|(_, points)| built.touches(points));
        if wave.is_empty() {
            *floating += 1;
            wave.push(rest.remove(0));
        }
        for (index, points) in wave {
            built.add(&points);
            order.push(index);
        }
        waiting = rest;
    }
    order
}

impl Plan {
    /// The plan for the model in `sources`; `ship` is built from the stern
    /// forwards, a station from its middle outwards.  `None` without triangles.
    pub(crate) fn new(sources: &[Source], ship: bool) -> Option<Self> {
        let mut bodies: Vec<Body> = sources
            .iter()
            .enumerate()
            .flat_map(|(index, source)| bodies(source, index))
            .collect();
        if bodies.is_empty() {
            return None;
        }
        let low = bodies.iter().fold(Vec3::INFINITY, |low, b| low.min(b.low));
        let high = bodies
            .iter()
            .fold(Vec3::NEG_INFINITY, |high, b| high.max(b.high));
        let size = high - low;
        let diagonal = size.length();
        let spacing = (diagonal / 300.0).clamp(0.4, 2.0);
        let thickness = (diagonal / 260.0).clamp(0.18, 1.6);
        let axis = if !ship && size.x > 1.3 * size.z { 0 } else { 2 };
        // Largest first.
        bodies.sort_by(|a, b| b.area.total_cmp(&a.area).then(a.source.cmp(&b.source)));

        // The skin: the large bodies which carry most of the surface.
        let whole: f32 = bodies.iter().map(|b| b.area).sum();
        let finishing = |body: &Body| sources[body.source].finishing;
        let mut skin = Vec::new();
        let mut covered = 0.0;
        for (index, body) in bodies.iter().enumerate() {
            if finishing(body) {
                continue;
            }
            let large = (body.high - body.low).length() >= 0.25 * diagonal;
            if skin.is_empty() || (covered < 0.62 * whole && large) || covered < 0.45 * whole {
                covered += body.area;
                skin.push(index);
            }
        }

        // Cut the skin into slabs.
        let length = size[axis].max(1e-3);
        let count = ((length / 16.0).round() as usize).clamp(6, 20);
        let step = length / count as f32;
        let mut slabs: Vec<Slab> = (0..count)
            .map(|k| Slab {
                low: low[axis] + step * k as f32,
                high: if k + 1 == count {
                    high[axis]
                } else {
                    low[axis] + step * (k + 1) as f32
                },
                chunks: sources.iter().map(|_| Chunk::default()).collect(),
                outline: Vec::new(),
                centre: None,
            })
            .collect();
        let slab_of = |v: f32| (((v - low[axis]) / step).floor().max(0.0) as usize).min(count - 1);
        for &index in &skin {
            let body = &bodies[index];
            let source = &sources[body.source];
            for triangle in &body.triangles {
                let corners = triangle.map(|i| source.vertices[i as usize]);
                let from = corners
                    .iter()
                    .fold(f32::INFINITY, |m, v| m.min(v.position[axis]));
                let to = corners
                    .iter()
                    .fold(f32::NEG_INFINITY, |m, v| m.max(v.position[axis]));
                let (first, last) = (slab_of(from), slab_of(to));
                if first == last {
                    slabs[first].chunks[body.source].fan(&corners);
                    continue;
                }
                for slab in &mut slabs[first..=last] {
                    let cut = clip(&corners, axis, slab.low, -1.0);
                    let cut = clip(&cut, axis, slab.high, 1.0);
                    let area = cut
                        .windows(2)
                        .skip(1)
                        .map(|w| {
                            (w[0].position - cut[0].position)
                                .cross(w[1].position - cut[0].position)
                                .length()
                        })
                        .sum::<f32>();
                    if area > 1e-5 {
                        slab.chunks[body.source].fan(&cut);
                    }
                }
            }
        }

        // Outline and keel point of every slab: from its skin, or from
        // whatever lies in it.
        for slab in &mut slabs {
            let mut points: Vec<Vec3> = slab
                .chunks
                .iter()
                .flat_map(|chunk| chunk.vertices.iter().map(|v| v.position))
                .collect();
            if points.is_empty() {
                points = sources
                    .iter()
                    .flat_map(|source| source.vertices.iter().map(|v| v.position))
                    .filter(|p| p[axis] >= slab.low && p[axis] <= slab.high)
                    .collect();
            }
            if points.is_empty() {
                continue;
            }
            let outline = hull2(points.iter().map(|&p| across(p, axis)).collect());
            let (mut min, mut max) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
            for &p in &outline {
                min = min.min(p);
                max = max.max(p);
            }
            let middle = (min + max) / 2.0;
            let along = (slab.low + slab.high) / 2.0;
            slab.centre = Some(placed(middle, along, axis));
            // Inside the skin.
            let inset: Vec<Vec2> = outline
                .iter()
                .map(|&p| middle + (p - middle) * 0.86)
                .collect();
            slab.outline = thin(inset, thickness * 4.0);
        }
        // Slabs without geometry take the line between their neighbours.
        let known: Vec<(usize, Vec3)> = slabs
            .iter()
            .enumerate()
            .filter_map(|(k, slab)| Some((k, slab.centre?)))
            .collect();
        let keel: Vec<Vec3> = (0..count)
            .map(|k| {
                let before = known.iter().rev().find(|(i, _)| *i <= k);
                let after = known.iter().find(|(i, _)| *i >= k);
                match (before, after) {
                    (Some(&(i, a)), Some(&(j, b))) if i != j => {
                        a.lerp(b, (k - i) as f32 / (j - i) as f32)
                    }
                    (Some(&(_, a)), _) => a,
                    (_, Some(&(_, b))) => b,
                    _ => (low + high) / 2.0,
                }
            })
            .collect();

        // The order of the slabs.
        let mut order: Vec<usize> = (0..count).collect();
        if ship {
            // The bow looks along -Z: from the stern forwards.
            order.reverse();
        } else {
            let middle = (count - 1) as f32 / 2.0;
            order.sort_by(|&a, &b| {
                (a as f32 - middle)
                    .abs()
                    .total_cmp(&(b as f32 - middle).abs())
                    .then(a.cmp(&b))
            });
        }
        let mut turn = vec![0; count];
        for (place, &k) in order.iter().enumerate() {
            turn[k] = place;
        }
        let rank = |point: Vec3| turn[slab_of(point[axis])] as f32 + 1e-4 * point.y;

        let mut built = Built {
            cell: spacing.max(1.0),
            cells: HashSet::new(),
        };
        let mut floating = 0;
        let mut drafts: Vec<Draft> = Vec::new();

        // Keel: from slab to slab, in the order of the slabs.
        let segments: Vec<Chunk> = order
            .iter()
            .enumerate()
            .map(|(place, &k)| {
                let mut chunk = Chunk::default();
                // Back to the neighbour which is already there.
                let neighbour = order[..place]
                    .iter()
                    .copied()
                    .find(|&n| n.abs_diff(k) == 1)
                    .unwrap_or(k);
                if neighbour == k {
                    let mut half = Vec3::ZERO;
                    half[axis] = step * 0.5;
                    chunk.beam(keel[k] - half, keel[k] + half, thickness * 1.8);
                } else {
                    chunk.beam(keel[neighbour], keel[k], thickness * 1.8);
                }
                chunk
            })
            .collect();
        for run in runs(segments, STAGES[0].2) {
            drafts.push(Draft {
                stage: Stage::Keel,
                chunks: run.into_iter().map(|chunk| (SCAFFOLD, chunk)).collect(),
            });
        }
        // Frames: the outline of every slab with spokes to the keel.
        let frames: Vec<Chunk> = order
            .iter()
            .filter(|&&k| slabs[k].outline.len() >= 2)
            .map(|&k| {
                let along = (slabs[k].low + slabs[k].high) / 2.0;
                let ring: Vec<Vec3> = slabs[k]
                    .outline
                    .iter()
                    .map(|&p| placed(p, along, axis))
                    .collect();
                let mut chunk = Chunk::default();
                for i in 0..ring.len() {
                    chunk.beam(ring[i], ring[(i + 1) % ring.len()], thickness);
                }
                // Spokes to the outermost corners.
                let flat = across(keel[k], axis);
                for direction in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                    let corner = slabs[k]
                        .outline
                        .iter()
                        .max_by(|a, b| {
                            (**a - flat)
                                .dot(direction)
                                .total_cmp(&(**b - flat).dot(direction))
                        })
                        .copied();
                    if let Some(corner) = corner {
                        chunk.beam(keel[k], placed(corner, along, axis), thickness);
                    }
                }
                chunk
            })
            .collect();
        for run in runs(frames, STAGES[1].2) {
            drafts.push(Draft {
                stage: Stage::Frames,
                chunks: run.into_iter().map(|chunk| (SCAFFOLD, chunk)).collect(),
            });
        }
        for draft in &drafts {
            for (_, chunk) in &draft.chunks {
                built.add(&chunk.samples(spacing));
            }
        }

        // The other bodies, with the points on their surface.
        let points_of = |index: usize| {
            let body = &bodies[index];
            let source = &sources[body.source];
            let mut points = Vec::new();
            for triangle in &body.triangles {
                let [a, b, c] = triangle.map(|i| source.vertices[i as usize].position);
                sample(a, b, c, spacing, |p| points.push(p));
            }
            points
        };
        let in_skin: HashSet<usize> = skin.iter().copied().collect();
        let mut inner = Vec::new();
        let mut upper = Vec::new();
        let mut details = Vec::new();
        for (index, body) in bodies.iter().enumerate() {
            if in_skin.contains(&index) {
                continue;
            }
            let extent = (body.high - body.low).length();
            if finishing(body) || extent < 0.035 * diagonal {
                details.push((index, points_of(index)));
                continue;
            }
            let k = slab_of(body.centre()[axis]);
            let flat = across(keel[k], axis);
            let reach = slabs[k]
                .outline
                .iter()
                .fold(Vec2::ZERO, |m, &p| m.max((p - flat).abs()));
            let deep = [body.low, body.high]
                .iter()
                .all(|&p| (across(p, axis) - flat).abs().cmple(reach * 0.65).all());
            let points = points_of(index);
            if deep && built.touches(&points) {
                inner.push((index, points));
            } else {
                upper.push((index, points));
            }
        }

        let grouped = |stage: Stage, order: Vec<usize>, drafts: &mut Vec<Draft>| {
            let most = STAGES.iter().find(|s| s.0 == stage).map_or(1, |s| s.2);
            for run in runs(order, most) {
                let mut chunks: Vec<Chunk> = sources.iter().map(|_| Chunk::default()).collect();
                for index in run {
                    let body = &bodies[index];
                    chunks[body.source].body(&sources[body.source], body);
                }
                drafts.push(Draft {
                    stage,
                    chunks: chunks.into_iter().enumerate().collect(),
                });
            }
        };
        let inner = grow(sources, &bodies, inner, &mut built, rank, &mut floating);
        grouped(Stage::Inner, inner, &mut drafts);

        // Skin, slab by slab.
        for &k in &order {
            let chunks: Vec<(usize, Chunk)> = std::mem::take(&mut slabs[k].chunks)
                .into_iter()
                .enumerate()
                .filter(|(_, chunk)| !chunk.triangles.is_empty())
                .collect();
            if chunks.is_empty() {
                continue;
            }
            for (_, chunk) in &chunks {
                built.add(&chunk.samples(spacing));
            }
            drafts.push(Draft {
                stage: Stage::Skin,
                chunks,
            });
        }
        let upper = grow(sources, &bodies, upper, &mut built, rank, &mut floating);
        grouped(Stage::Upper, upper, &mut drafts);
        let details = grow(sources, &bodies, details, &mut built, rank, &mut floating);
        grouped(Stage::Details, details, &mut drafts);

        // The scaffold stays until the whole structure carries itself: what
        // the skin alone does not join is held by the superstructure.
        let carried = drafts
            .iter()
            .rposition(|d| matches!(d.stage, Stage::Skin | Stage::Upper));

        // Times: every stage gets its share, its steps share it equally.
        let present: f32 = STAGES
            .iter()
            .filter(|(stage, ..)| drafts.iter().any(|d| d.stage == *stage))
            .map(|(_, share, _)| share)
            .sum();
        let mut at = 0.0;
        let mut steps = Vec::new();
        let mut pieces = Vec::new();
        let in_stage: HashMap<Stage, usize> = STAGES
            .iter()
            .map(|(stage, ..)| (*stage, drafts.iter().filter(|d| d.stage == *stage).count()))
            .collect();
        let (mut low, mut high) = (low, high);
        for (number, draft) in drafts.into_iter().enumerate() {
            let share = STAGES
                .iter()
                .find(|s| s.0 == draft.stage)
                .map_or(0.0, |s| s.1);
            let slot = share / present / in_stage[&draft.stage] as f32;
            let mut points = Vec::new();
            // One point per small cell is enough.
            let mut taken = HashSet::new();
            // One mesh per source and take-down step.
            let mut merged: Vec<(usize, Option<usize>, Chunk)> = Vec::new();
            for (source, chunk) in draft.chunks {
                if chunk.triangles.is_empty() {
                    continue;
                }
                let until = carried.filter(|_| source == SCAFFOLD);
                match merged
                    .iter_mut()
                    .find(|(s, u, _)| *s == source && *u == until)
                {
                    Some((_, _, into)) => {
                        let first = into.vertices.len() as u32;
                        into.vertices.extend(chunk.vertices);
                        into.triangles
                            .extend(chunk.triangles.iter().map(|t| t.map(|i| i + first)));
                    }
                    None => merged.push((source, until, chunk)),
                }
            }
            for (source, until, chunk) in merged {
                let samples = chunk.samples(spacing);
                for &p in &samples {
                    low = low.min(p);
                    high = high.max(p);
                }
                points.extend(
                    samples
                        .into_iter()
                        .filter(|&p| taken.insert((p / (spacing * 0.7)).round().as_ivec3())),
                );
                pieces.push(Piece {
                    step: number,
                    until,
                    source,
                    vertices: chunk.vertices,
                    triangles: chunk.triangles,
                });
            }
            steps.push(Step {
                stage: draft.stage,
                at,
                slot,
                points,
            });
            at += slot;
        }
        #[cfg(not(test))]
        let _ = floating;
        Some(Self {
            steps,
            pieces,
            low,
            high,
            axis,
            spacing,
            #[cfg(test)]
            floating,
        })
    }

    /// Whether the piece stands after `work` (share of the work, `0..=1`).
    pub(crate) fn stands(&self, piece: &Piece, work: f32) -> bool {
        work >= self.steps[piece.step].at
            && piece.until.is_none_or(|until| {
                let until = &self.steps[until];
                work < until.at + until.slot
            })
    }

    /// Whether the piece is just being welded.
    pub(crate) fn glows(&self, piece: &Piece, work: f32) -> bool {
        let step = &self.steps[piece.step];
        work < step.at + step.slot * 0.6
    }
}
