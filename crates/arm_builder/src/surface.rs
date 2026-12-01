//! Measurements on a muscle's surface: where it touches a bone, and its
//! centreline from origin to insertion.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::winding::WindingTree;
use nalgebra::Vector3;

use crate::BuildError;

/// One or more closed atlas surfaces prepared for distance and inside
/// tests: a bone, a group of bones, or another structure muscles attach to.
pub struct Bone {
    parts: Vec<(WindingTree, TriangleMesh)>,
}

/// Small triangles each triangle is divided into, per edge, when a surface
/// is averaged.
const DIVISIONS: usize = 4;

impl Bone {
    pub fn new(name: &str, meshes: Vec<TriangleMesh>) -> Result<Self, BuildError> {
        let mut parts = Vec::with_capacity(meshes.len());
        for mesh in meshes {
            let tree = WindingTree::new(&mesh)
                .map_err(|error| BuildError::Atlas(format!("bone `{name}`: {error}")))?;
            parts.push((tree, mesh));
        }
        if parts.is_empty() {
            return Err(BuildError::Atlas(format!("bone `{name}` has no surface")));
        }
        Ok(Self { parts })
    }

    /// Distance from `point` to the nearest surface; negative inside one.
    pub fn signed_distance(&self, point: &Vector3<f64>) -> f64 {
        self.parts
            .iter()
            .map(|(tree, _)| {
                let distance = tree.bvh().closest_point(point).distance;
                if tree.inside(point) {
                    -distance
                } else {
                    distance
                }
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// The point of the surfaces nearest to `point`.
    pub fn closest(&self, point: &Vector3<f64>) -> Option<Vector3<f64>> {
        self.parts
            .iter()
            .map(|(tree, _)| tree.bvh().closest_point(point))
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
            .map(|found| found.point)
    }

    /// How far inside a surface `point` lies; zero outside all of them.
    pub fn depth(&self, point: &Vector3<f64>) -> f64 {
        self.parts
            .iter()
            .filter(|(tree, _)| tree.bvh().bounds().contains(point) && tree.inside(point))
            .map(|(tree, _)| tree.bvh().closest_point(point).distance)
            .fold(0.0, f64::max)
    }

    /// Points spread evenly over the surface, each with the area it stands for.
    pub fn samples(&self) -> Vec<(Vector3<f64>, f64)> {
        let n = DIVISIONS;
        let mut out = Vec::new();
        for (_, mesh) in &self.parts {
            for index in 0..mesh.triangles().len() {
                let [a, b, c] = mesh.triangle(index);
                let share = (b - a).cross(&(c - a)).norm() / 2.0 / (n * n) as f64;
                // Centres of the n² small triangles the triangle divides into.
                for i in 0..n {
                    for k in 0..2 * (n - i) - 1 {
                        let third = if k % 2 == 1 { 2.0 / 3.0 } else { 1.0 / 3.0 };
                        let u = (i as f64 + third) / n as f64;
                        let v = ((k / 2) as f64 + third) / n as f64;
                        out.push((a + (b - a) * u + (c - a) * v, share));
                    }
                }
            }
        }
        out
    }

    /// The furthest point where the ray from `from` along the unit
    /// `direction` crosses the surfaces (own-mesh stage 7: the outermost
    /// bone on a ray from the humeral head's centre), with its distance.
    pub fn outermost_on_ray(
        &self,
        from: &Vector3<f64>,
        direction: &Vector3<f64>,
    ) -> Option<(Vector3<f64>, f64)> {
        let mut furthest: Option<f64> = None;
        for (_, mesh) in &self.parts {
            for index in 0..mesh.triangles().len() {
                let [a, b, c] = mesh.triangle(index);
                // Möller–Trumbore, both faces.
                let (e1, e2) = (b - a, c - a);
                let p = direction.cross(&e2);
                let det = e1.dot(&p);
                if det.abs() < 1e-18 {
                    continue;
                }
                let s = from - a;
                let u = s.dot(&p) / det;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let q = s.cross(&e1);
                let v = direction.dot(&q) / det;
                if v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let t = e2.dot(&q) / det;
                if t > 0.0 && furthest.is_none_or(|f| t > f) {
                    furthest = Some(t);
                }
            }
        }
        furthest.map(|t| (from + direction * t, t))
    }

    /// Every vertex of the surface's parts.
    pub fn vertices(&self) -> impl Iterator<Item = &Vector3<f64>> {
        self.parts.iter().flat_map(|(_, mesh)| mesh.vertices())
    }

    /// How far the surface reaches along `axis` either way from `point`:
    /// the least and the greatest height of its vertices.
    pub fn extent_along(&self, point: &Vector3<f64>, axis: &Vector3<f64>) -> (f64, f64) {
        self.parts
            .iter()
            .flat_map(|(_, mesh)| mesh.vertices())
            .map(|vertex| (vertex - point).dot(axis))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), height| {
                (low.min(height), high.max(height))
            })
    }

    /// The centre of the whole surface, by area.
    pub fn surface_centre(&self) -> Option<Vector3<f64>> {
        let (sum, total) = self
            .samples()
            .iter()
            .fold((Vector3::zeros(), 0.0), |(sum, total), (at, area)| {
                (sum + at * *area, total + area)
            });
        (total > 0.0).then(|| sum / total)
    }

    /// The centre of the part of the surface within `half_width` of the
    /// plane through `level` perpendicular to `axis` (put on that plane),
    /// and the mean distance of that part from the line through the centre
    /// along `axis`: where a bone's shaft is, and how thick.
    pub fn shaft_at(
        &self,
        level: &Vector3<f64>,
        axis: &Vector3<f64>,
        half_width: f64,
    ) -> Option<(Vector3<f64>, f64)> {
        let slab: Vec<(Vector3<f64>, f64)> = self
            .samples()
            .into_iter()
            .filter(|(at, _)| (at - level).dot(axis).abs() <= half_width)
            .collect();
        let total: f64 = slab.iter().map(|(_, area)| area).sum();
        if total <= 0.0 {
            return None;
        }
        let centre = slab
            .iter()
            .map(|(at, area)| at * *area)
            .sum::<Vector3<f64>>()
            / total;
        let centre = centre - axis * (centre - level).dot(axis);
        let radius = slab
            .iter()
            .map(|(at, area)| {
                let r = at - centre;
                (r - axis * r.dot(axis)).norm() * area
            })
            .sum::<f64>()
            / total;
        Some((centre, radius))
    }
}

#[derive(PartialEq)]
struct Visit {
    distance: f64,
    vertex: usize,
}

impl Eq for Visit {}

impl Ord for Visit {
    fn cmp(&self, other: &Self) -> Ordering {
        // Smallest distance first.
        other
            .distance
            .partial_cmp(&self.distance)
            .unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for Visit {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A muscle surface with the neighbours and the share of area of each vertex.
///
/// The atlas's polygon reduction left specks beside many surfaces: a few
/// triangles enclosing no volume, not joined to the muscle. Only the
/// connected part with the most area counts as the muscle.
pub struct Surface {
    pub mesh: TriangleMesh,
    neighbours: Vec<Vec<(usize, f64)>>,
    /// A third of the area of the triangles around each vertex.
    pub area: Vec<f64>,
    /// Whether each vertex belongs to the muscle itself.
    main: Vec<bool>,
}

impl Surface {
    pub fn new(mesh: TriangleMesh) -> Self {
        let count = mesh.vertices().len();
        let mut neighbours = vec![Vec::new(); count];
        let mut area = vec![0.0; count];
        for (index, corners) in mesh.triangles().iter().enumerate() {
            let [a, b, c] = mesh.triangle(index);
            let share = (b - a).cross(&(c - a)).norm() / 6.0;
            let ids = corners.map(|id| id as usize);
            for (k, &from) in ids.iter().enumerate() {
                area[from] += share;
                let to = ids[(k + 1) % 3];
                let length = (mesh.vertices()[from] - mesh.vertices()[to]).norm();
                neighbours[from].push((to, length));
                neighbours[to].push((from, length));
            }
        }
        // The connected part with the most area.
        let mut part = vec![usize::MAX; count];
        let mut areas: Vec<f64> = Vec::new();
        for start in 0..count {
            if part[start] != usize::MAX {
                continue;
            }
            let label = areas.len();
            let (mut total, mut stack) = (0.0, vec![start]);
            part[start] = label;
            while let Some(vertex) = stack.pop() {
                total += area[vertex];
                for &(next, _) in &neighbours[vertex] {
                    if part[next] == usize::MAX {
                        part[next] = label;
                        stack.push(next);
                    }
                }
            }
            areas.push(total);
        }
        let largest = areas
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(label, _)| label);
        let main = part.iter().map(|label| Some(*label) == largest).collect();
        Self {
            mesh,
            neighbours,
            area,
            main,
        }
    }

    /// Indices of the vertices of the muscle itself (not of the specks
    /// beside it) within `reach` of the bone's surface or inside it.
    pub fn touching(&self, bone: &Bone, reach: f64) -> Vec<usize> {
        self.mesh
            .vertices()
            .iter()
            .enumerate()
            .filter(|(index, vertex)| self.main[*index] && bone.signed_distance(vertex) <= reach)
            .map(|(index, _)| index)
            .collect()
    }

    /// Whether a vertex belongs to the muscle itself.
    pub fn is_main(&self, vertex: usize) -> bool {
        self.main[vertex]
    }

    /// Area-weighted mean position of the given vertices.
    pub fn centre_of(&self, vertices: &[usize]) -> Option<Vector3<f64>> {
        let total: f64 = vertices.iter().map(|&v| self.area[v]).sum();
        if total <= 0.0 {
            return None;
        }
        let sum: Vector3<f64> = vertices
            .iter()
            .map(|&v| self.mesh.vertices()[v] * self.area[v])
            .sum();
        Some(sum / total)
    }

    /// Distance of every vertex from the nearest of `sources`, measured along
    /// the surface's edges. Vertices that cannot be reached are infinite.
    pub fn distance_along_surface(&self, sources: &[usize]) -> Vec<f64> {
        let mut distance = vec![f64::INFINITY; self.neighbours.len()];
        let mut queue = BinaryHeap::new();
        for &source in sources {
            distance[source] = 0.0;
            queue.push(Visit {
                distance: 0.0,
                vertex: source,
            });
        }
        while let Some(Visit {
            distance: reached,
            vertex,
        }) = queue.pop()
        {
            if reached > distance[vertex] {
                continue;
            }
            for &(next, length) in &self.neighbours[vertex] {
                let candidate = reached + length;
                if candidate < distance[next] {
                    distance[next] = candidate;
                    queue.push(Visit {
                        distance: candidate,
                        vertex: next,
                    });
                }
            }
        }
        distance
    }

    /// The centreline: area-weighted centres of bands of equal distance along
    /// the surface from `sources`, each band `width` wide, out to `limit`.
    pub fn centreline(&self, distance: &[f64], width: f64, limit: f64) -> Vec<Vector3<f64>> {
        let bands = (limit / width).ceil().max(1.0) as usize;
        let mut sums = vec![Vector3::zeros(); bands];
        let mut weights = vec![0.0; bands];
        for (vertex, &along) in distance.iter().enumerate() {
            if along > 0.0 && along <= limit {
                let band = ((along / width) as usize).min(bands - 1);
                sums[band] += self.mesh.vertices()[vertex] * self.area[vertex];
                weights[band] += self.area[vertex];
            }
        }
        sums.iter()
            .zip(&weights)
            .filter(|(_, &weight)| weight > 0.0)
            .map(|(sum, weight)| sum / *weight)
            .collect()
    }
}
