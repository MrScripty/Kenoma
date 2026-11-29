//! Triangle surface meshes: bulk measures, normals and connectivity.

use nalgebra::{Matrix3, Vector3};

use super::distance::is_thinner_than;

/// A triangle whose height is at most this fraction of its longest side is
/// counted as having no area.
const DEGENERATE_HEIGHT_RATIO: f64 = 1e-8;

/// An axis-aligned box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vector3<f64>,
    pub max: Vector3<f64>,
}

impl Aabb {
    /// The smallest box holding every point, or `None` when there are none.
    pub fn around<'a>(points: impl IntoIterator<Item = &'a Vector3<f64>>) -> Option<Self> {
        let mut points = points.into_iter();
        let first = points.next()?;
        let start = Self {
            min: *first,
            max: *first,
        };
        Some(points.fold(start, |bounds, point| {
            bounds.union(&Self {
                min: *point,
                max: *point,
            })
        }))
    }

    /// The smallest box holding both boxes.
    pub fn union(&self, other: &Self) -> Self {
        Self {
            min: self.min.zip_map(&other.min, f64::min),
            max: self.max.zip_map(&other.max, f64::max),
        }
    }

    pub fn centre(&self) -> Vector3<f64> {
        (self.min + self.max) * 0.5
    }

    /// Edge lengths of the box.
    pub fn size(&self) -> Vector3<f64> {
        self.max - self.min
    }

    /// Whether the point is in the box, faces included.
    pub fn contains(&self, point: &Vector3<f64>) -> bool {
        (0..3).all(|axis| point[axis] >= self.min[axis] && point[axis] <= self.max[axis])
    }

    /// Squared distance from the point to the box, zero inside it (Ericson,
    /// *Real-Time Collision Detection*, 2005, section 5.1.3).
    pub fn squared_distance_to(&self, point: &Vector3<f64>) -> f64 {
        (0..3)
            .map(|axis| {
                let outside = (self.min[axis] - point[axis])
                    .max(point[axis] - self.max[axis])
                    .max(0.0);
                outside * outside
            })
            .sum()
    }
}

/// Why a mesh could not be built.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum MeshError {
    #[error("vertex {vertex} has a coordinate that is not finite")]
    NonFiniteVertex { vertex: usize },
    #[error(
        "triangle {triangle} refers to vertex {index}, but the mesh has {vertex_count} vertices"
    )]
    IndexOutOfRange {
        triangle: usize,
        index: u32,
        vertex_count: usize,
    },
}

/// How the triangles of a mesh are joined along their edges.
///
/// Two triangles are joined only where they use the same vertex *indices*. A
/// mesh that repeats vertices along a seam therefore reports boundary edges
/// there even though the surface has no gap; see [`TriangleMesh::welded`].
/// Triangles that use a vertex twice have no area and are left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Topology {
    /// Distinct edges.
    pub edges: usize,
    /// Edges used by one triangle only: the rim of a hole or of an open sheet.
    pub boundary_edges: usize,
    /// Edges used by more than two triangles.
    pub non_manifold_edges: usize,
    /// Edges whose two triangles run along them in the same direction, which
    /// means the two triangles face opposite ways.
    pub inconsistent_edges: usize,
    /// Groups of triangles connected through shared vertices.
    pub connected_components: usize,
}

impl Topology {
    /// Whether every edge is shared by exactly two triangles, so the surface
    /// has no rim and encloses a volume.
    pub fn is_closed(&self) -> bool {
        self.edges > 0 && self.boundary_edges == 0 && self.non_manifold_edges == 0
    }

    /// Closed, with all triangles facing the same way across every edge. The
    /// signed volume and the winding number of such a mesh are exact; whether
    /// the common direction is outwards shows in the sign of
    /// [`TriangleMesh::signed_volume`].
    pub fn is_closed_and_oriented(&self) -> bool {
        self.is_closed() && self.inconsistent_edges == 0
    }
}

/// A surface made of triangles.
///
/// Every triangle index refers to an existing vertex and every coordinate is
/// finite; [`TriangleMesh::new`] checks both. Triangles of no area are
/// allowed, because real meshes contain them, and can be counted with
/// [`TriangleMesh::degenerate_triangle_count`].
#[derive(Clone, Debug, PartialEq)]
pub struct TriangleMesh {
    vertices: Vec<Vector3<f64>>,
    triangles: Vec<[u32; 3]>,
}

impl TriangleMesh {
    pub fn new(vertices: Vec<Vector3<f64>>, triangles: Vec<[u32; 3]>) -> Result<Self, MeshError> {
        if let Some(vertex) = vertices
            .iter()
            .position(|v| !v.iter().all(|x| x.is_finite()))
        {
            return Err(MeshError::NonFiniteVertex { vertex });
        }
        for (triangle, corners) in triangles.iter().enumerate() {
            if let Some(&index) = corners.iter().find(|&&i| i as usize >= vertices.len()) {
                return Err(MeshError::IndexOutOfRange {
                    triangle,
                    index,
                    vertex_count: vertices.len(),
                });
            }
        }
        Ok(Self {
            vertices,
            triangles,
        })
    }

    pub fn vertices(&self) -> &[Vector3<f64>] {
        &self.vertices
    }

    pub fn triangles(&self) -> &[[u32; 3]] {
        &self.triangles
    }

    /// Corner positions of triangle `index`.
    pub fn triangle(&self, index: usize) -> [Vector3<f64>; 3] {
        self.corners(&self.triangles[index])
    }

    fn corners(&self, triangle: &[u32; 3]) -> [Vector3<f64>; 3] {
        triangle.map(|index| self.vertices[index as usize])
    }

    fn all_corners(&self) -> impl Iterator<Item = [Vector3<f64>; 3]> + '_ {
        self.triangles.iter().map(|triangle| self.corners(triangle))
    }

    /// The box around all vertices, or `None` for a mesh without vertices.
    pub fn bounds(&self) -> Option<Aabb> {
        Aabb::around(&self.vertices)
    }

    pub fn surface_area(&self) -> f64 {
        self.all_corners()
            .map(|[a, b, c]| 0.5 * (b - a).cross(&(c - a)).norm())
            .sum()
    }

    /// Volume enclosed by the surface, by the divergence theorem: the sum of
    /// the signed volumes of the tetrahedra joining each triangle to one
    /// reference point.
    ///
    /// For a closed, outward-oriented mesh this is the enclosed volume and
    /// does not depend on the reference point; it is negative when the
    /// triangles face inwards. For an open mesh there is no enclosed volume.
    /// The value returned is then the volume of the body obtained by closing
    /// every hole with a cone to the centre of the bounding box, which is a
    /// rough guide for a small hole and meaningless for an open sheet.
    pub fn signed_volume(&self) -> f64 {
        self.volume_moments()
            .map_or(0.0, |(six_volumes, _, _)| six_volumes / 6.0)
    }

    /// Centre of the enclosed volume (the centre of mass of a body of uniform
    /// density), or `None` when the surface encloses no volume to speak of.
    /// Like [`Self::signed_volume`] it is only meaningful for a closed mesh.
    pub fn volume_centroid(&self) -> Option<Vector3<f64>> {
        let (six_volumes, moment, reference) = self.volume_moments()?;
        let scale = self.bounds()?.size().norm();
        // Rounding alone gives an open sheet a volume of this order.
        if six_volumes.abs() <= 1e-12 * scale.powi(3) {
            return None;
        }
        // The centroid of a tetrahedron is the mean of its four corners, and
        // the fourth corner here is the reference point at the local origin.
        Some(reference + moment / (4.0 * six_volumes))
    }

    /// Six times the signed volume, the sum over tetrahedra of six times
    /// their volume times the sum of their three surface corners, and the
    /// reference point those corners are measured from.
    fn volume_moments(&self) -> Option<(f64, Vector3<f64>, Vector3<f64>)> {
        // Measuring from the middle of the mesh rather than the coordinate
        // origin keeps the terms small, so less is lost to cancellation when
        // the mesh sits far from the origin.
        let reference = self.bounds()?.centre();
        let mut six_volumes = 0.0;
        let mut moment = Vector3::zeros();
        for [a, b, c] in self.all_corners() {
            let (a, b, c) = (a - reference, b - reference, c - reference);
            let six_volume = a.dot(&b.cross(&c));
            six_volumes += six_volume;
            moment += (a + b + c) * six_volume;
        }
        Some((six_volumes, moment, reference))
    }

    /// One unit normal per vertex: the mean of the normals of the triangles
    /// around it, weighted by their areas. A vertex that belongs to no
    /// triangle of positive area gets the zero vector.
    pub fn vertex_normals(&self) -> Vec<Vector3<f64>> {
        let mut normals = vec![Vector3::zeros(); self.vertices.len()];
        for triangle in &self.triangles {
            let [a, b, c] = self.corners(triangle);
            // The cross product's length is twice the triangle's area.
            let weighted = (b - a).cross(&(c - a));
            for &index in triangle {
                normals[index as usize] += weighted;
            }
        }
        for normal in &mut normals {
            *normal = normal.try_normalize(0.0).unwrap_or_else(Vector3::zeros);
        }
        normals
    }

    /// The mesh with every vertex `x` moved to `linear * x + translation`.
    ///
    /// A map that mirrors (negative determinant) would turn the surface
    /// inside out, so the triangles are reversed to keep their normals on the
    /// same side of the body.
    pub fn transformed(
        &self,
        linear: &Matrix3<f64>,
        translation: &Vector3<f64>,
    ) -> Result<Self, MeshError> {
        let vertices = self
            .vertices
            .iter()
            .map(|vertex| linear * vertex + translation)
            .collect();
        let moved = Self::new(vertices, self.triangles.clone())?;
        Ok(if linear.determinant() < 0.0 {
            moved.flipped()
        } else {
            moved
        })
    }

    /// The same surface with every triangle facing the other way.
    pub fn flipped(&self) -> Self {
        Self {
            vertices: self.vertices.clone(),
            triangles: self.triangles.iter().map(|&[a, b, c]| [a, c, b]).collect(),
        }
    }

    /// The same surface with vertices at exactly the same position merged
    /// into one, keeping the first of each group.
    ///
    /// Files often repeat a vertex wherever its normal or texture coordinate
    /// differs, which splits the surface along seams as far as its indices
    /// can tell. Welding restores the connectivity so [`Self::topology`] can
    /// say whether the surface is really closed. Vertices that merely lie
    /// close together are left alone.
    pub fn welded(&self) -> Self {
        // Adding zero turns -0.0 into +0.0, so the two compare as one position.
        let key = |index: usize| self.vertices[index].map(|x| x + 0.0);
        let same = |a: usize, b: usize| key(a) == key(b);
        let mut order: Vec<usize> = (0..self.vertices.len()).collect();
        order.sort_unstable_by(|&a, &b| {
            let (ka, kb) = (key(a), key(b));
            ka.x.total_cmp(&kb.x)
                .then(ka.y.total_cmp(&kb.y))
                .then(ka.z.total_cmp(&kb.z))
                .then(a.cmp(&b))
        });
        // The first vertex of each run of equal positions is the lowest index.
        let mut kept = vec![0_usize; self.vertices.len()];
        let mut first_of_run = 0;
        for (rank, &index) in order.iter().enumerate() {
            if rank > 0 && !same(index, order[rank - 1]) {
                first_of_run = rank;
            }
            kept[index] = order[first_of_run];
        }
        let mut renumbered = vec![0_u32; self.vertices.len()];
        let mut vertices = Vec::new();
        for (index, vertex) in self.vertices.iter().enumerate() {
            if kept[index] == index {
                // A kept vertex never moves to a higher index, so a number
                // that a triangle could hold before still fits afterwards.
                renumbered[index] = u32::try_from(vertices.len()).unwrap_or(u32::MAX);
                vertices.push(*vertex);
            }
        }
        let triangles = self
            .triangles
            .iter()
            .map(|triangle| triangle.map(|index| renumbered[kept[index as usize]]))
            .collect();
        Self {
            vertices,
            triangles,
        }
    }

    /// Number of triangles with no area to speak of: a repeated vertex, or
    /// corners so nearly in line that the triangle's height is under 1e-8 of
    /// its longest side.
    pub fn degenerate_triangle_count(&self) -> usize {
        self.all_corners()
            .filter(|[a, b, c]| is_thinner_than(a, b, c, DEGENERATE_HEIGHT_RATIO))
            .count()
    }

    /// Counts that say whether the surface is closed, in one piece and
    /// consistently oriented.
    pub fn topology(&self) -> Topology {
        // Every triangle side as (lower index, higher index, whether the
        // triangle runs from the lower to the higher).
        let mut sides: Vec<(u32, u32, bool)> = Vec::with_capacity(3 * self.triangles.len());
        let mut groups = DisjointSets::new(self.vertices.len());
        let mut used = vec![false; self.vertices.len()];
        for &[a, b, c] in &self.triangles {
            if a == b || b == c || c == a {
                continue;
            }
            for (from, to) in [(a, b), (b, c), (c, a)] {
                sides.push((from.min(to), from.max(to), from < to));
                used[from as usize] = true;
            }
            groups.join(a as usize, b as usize);
            groups.join(b as usize, c as usize);
        }
        sides.sort_unstable();

        let mut topology = Topology {
            edges: 0,
            boundary_edges: 0,
            non_manifold_edges: 0,
            inconsistent_edges: 0,
            connected_components: 0,
        };
        for edge in sides.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
            topology.edges += 1;
            match edge.len() {
                1 => topology.boundary_edges += 1,
                2 => {
                    if edge[0].2 == edge[1].2 {
                        topology.inconsistent_edges += 1;
                    }
                }
                _ => topology.non_manifold_edges += 1,
            }
        }
        topology.connected_components = (0..self.vertices.len())
            .filter(|&vertex| used[vertex] && groups.root(vertex) == vertex)
            .count();
        topology
    }
}

/// Union–find over vertex indices, with path halving.
struct DisjointSets {
    parent: Vec<usize>,
}

impl DisjointSets {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
        }
    }

    fn root(&mut self, mut item: usize) -> usize {
        while self.parent[item] != item {
            self.parent[item] = self.parent[self.parent[item]];
            item = self.parent[item];
        }
        item
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        // Keeping the lower index as the root makes the result independent of
        // the order in which triangles are listed.
        self.parent[a.max(b)] = a.min(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_distance_is_zero_inside_and_euclidean_outside() {
        let bounds = Aabb {
            min: Vector3::new(-1.0, -2.0, -3.0),
            max: Vector3::new(1.0, 2.0, 3.0),
        };
        assert_eq!(
            bounds.squared_distance_to(&Vector3::new(0.5, -1.0, 2.0)),
            0.0
        );
        assert_eq!(
            bounds.squared_distance_to(&Vector3::new(1.0, 2.0, 3.0)),
            0.0
        );
        // Beyond the +x face by 2: distance 2. Beyond a corner by (3, 4, 12): distance 13.
        assert_eq!(
            bounds.squared_distance_to(&Vector3::new(3.0, 0.0, 0.0)),
            4.0
        );
        assert_eq!(
            bounds.squared_distance_to(&Vector3::new(4.0, 6.0, -15.0)),
            169.0
        );
        assert!(bounds.contains(&Vector3::new(1.0, -2.0, 0.0)));
        assert!(!bounds.contains(&Vector3::new(1.0, -2.0, 3.1)));
    }

    #[test]
    fn disjoint_sets_keep_the_lowest_member_as_root() {
        let mut sets = DisjointSets::new(6);
        sets.join(4, 2);
        sets.join(5, 4);
        sets.join(1, 3);
        assert_eq!([sets.root(2), sets.root(4), sets.root(5)], [2, 2, 2]);
        assert_eq!([sets.root(1), sets.root(3)], [1, 1]);
        assert_eq!(sets.root(0), 0);
    }
}
