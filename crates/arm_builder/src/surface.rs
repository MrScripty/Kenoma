//! Measurements on a muscle's surface: where it touches a bone, and its
//! centreline from origin to insertion.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::winding::WindingTree;
use nalgebra::Vector3;

use crate::BuildError;

/// A bone prepared for distance and inside tests.
pub struct Bone {
    tree: WindingTree,
}

impl Bone {
    pub fn new(name: &str, mesh: &TriangleMesh) -> Result<Self, BuildError> {
        let tree = WindingTree::new(mesh)
            .map_err(|error| BuildError::Atlas(format!("bone `{name}`: {error}")))?;
        Ok(Self { tree })
    }

    fn bvh(&self) -> &Bvh {
        self.tree.bvh()
    }

    /// Distance from `point` to the bone's surface; negative inside the bone.
    pub fn signed_distance(&self, point: &Vector3<f64>) -> f64 {
        let distance = self.bvh().closest_point(point).distance;
        if self.tree.inside(point) {
            -distance
        } else {
            distance
        }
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
pub struct Surface {
    pub mesh: TriangleMesh,
    neighbours: Vec<Vec<(usize, f64)>>,
    /// A third of the area of the triangles around each vertex.
    pub area: Vec<f64>,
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
        Self {
            mesh,
            neighbours,
            area,
        }
    }

    /// Indices of the vertices within `reach` of the bone's surface or inside it.
    pub fn touching(&self, bone: &Bone, reach: f64) -> Vec<usize> {
        self.mesh
            .vertices()
            .iter()
            .enumerate()
            .filter(|(_, vertex)| bone.signed_distance(vertex) <= reach)
            .map(|(index, _)| index)
            .collect()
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
