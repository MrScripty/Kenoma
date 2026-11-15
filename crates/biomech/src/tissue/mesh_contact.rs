//! Contact between two deformable bodies against the other body's deformed
//! surface as drawn: its triangles, each vertex carried by the other body's
//! lattice.
//!
//! # Why
//!
//! [`super::surface_contact`] reads the other body B from a smooth surface
//! reconstructed over a radius of 6 to 9 mm. On the atlas's surfaces of the
//! flexors on the front of the upper arm that reconstruction misreads the
//! depth of points inside B by 1 to 4.5 mm where B tapers or curves within
//! its radius (the tapering lower end of the short head of biceps, the upper
//! end of brachialis), and its gradient grows without bound where the
//! normals within the radius nearly cancel (the measurement
//! `measure_how_the_smooth_surfaces_read_each_other` of
//! `biomech_arm/tests/tissue_muscles.rs`). Overlap is judged on the
//! triangles themselves ([`super::overlap`]), so a contact that is to keep
//! it within a millimetre has to read the same triangles.
//!
//! # The distance
//!
//! For a point `x` of body A, `p` is the point of B's deformed surface
//! closest to `x` ([`crate::geometry::bvh::Bvh::closest_point_within`]),
//! and the signed distance is `g = s |x − p|`, with `s` negative where `x`
//! lies inside B. The side is read from the normal of the feature `p` lies
//! on: a triangle's own normal where `p` is inside a triangle, the sum of
//! the two triangles' normals where it is on an edge, and the sum of the
//! normals of the triangles round a vertex, each weighted by its angle
//! there, where it is at a vertex (a construction; the tests check the side
//! against the winding number of the closed surface). Only points within
//! [`MeshContact::reach`] of B are looked at: a point deeper in B than half
//! B's thickness would be read against B's far side.
//!
//! The distance is continuous wherever the closest point is unique. Its
//! gradient with respect to `x` is the unit vector `s (x − p)/|x − p|`; with
//! respect to the three corners of the triangle `p` lies on it is minus that
//! vector times each corner's barycentric weight (the closest point moves
//! with the triangle; how it slides along the triangle does not change the
//! distance to first order). That gradient changes direction, but not
//! size, where a point inside B crosses from being closest to one triangle
//! to being closest to another: the force on the point keeps its size and
//! turns by the angle between the two triangles. No point can lie inside B
//! and outside it at once, so unlike [`super::surface_contact`] nothing
//! fades.
//!
//! # Energy and forces
//!
//! The energy is the penalty of [`super::contact`], `½ k A g²` for
//! `g + offset < 0`, its gradient exact with respect to A's point and B's
//! three corners, carried to the nodes of the lattices by their trilinear
//! weights. The stiffness given to the search is the Gauss–Newton part
//! `k A ∇g ∇gᵀ`, as in [`super::surface_contact`]. Action equals reaction:
//! the force on B's corners sums to minus the force on A's point.
//!
//! # What it does on the atlas arm, so far
//!
//! Measured on 8 mm cubes, relaxed, in the atlas pose
//! (`biomech_arm/tests/tissue_muscles.rs`, `measure_overlap_in_the_atlas_pose`
//! with `TISSUE_CONTACT=mesh`). With the penalty of the contact with bone
//! (sized for 1 MPa at a twentieth of a cube), settling the two heads of
//! biceps with brachialis passes five of its six stages and then crawls at
//! one node of the long head's belly, 0.1 to 0.2 N unbalanced after 400
//! iterations; the same with only one body of each pair pressing on the
//! other. With a tenth of that penalty (an experiment, not a sourced
//! value) it settles: deepest penetration 0.52 mm by the contact's own
//! account. The independent measure of [`super::overlap`] still finds the
//! long head 1.80 mm inside brachialis at one triangle centre, where the
//! chord of the deformed triangle lies 1.66 mm from the contact's point at
//! that triangle's embedded centre. Settling the three heads of triceps
//! with it at a tenth of the penalty, before a curl, stopped after 56
//! iterations with 0.29 N unbalanced: the line search found no step down,
//! as it can at the turn of the force where a point inside crosses from one
//! closest triangle to the next. It is therefore not used in the curls.

use std::collections::HashMap;

use nalgebra::{Matrix3, Vector3};

use super::contact::{ContactPoint, ContactSettings, ContactSurface};
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;
use crate::geometry::bvh::Bvh;
use crate::geometry::mesh::TriangleMesh;

/// Barycentric weights below this count as zero when the side is read: the
/// closest point then lies on an edge or at a vertex.
const ON_FEATURE: f64 = 1e-9;

/// The surface of the body that is pressed on, as the system's nodes carry
/// it, with which triangles meet at each edge and vertex.
#[derive(Clone, Debug)]
pub struct CarriedMesh {
    /// Each vertex: the eight nodes that carry it and their weights (the
    /// area is not used).
    pub vertices: Vec<ContactPoint>,
    /// Triangles, outward by the right-hand rule.
    pub triangles: Vec<[u32; 3]>,
    /// The triangles on each edge, keyed by its two vertices in increasing
    /// order.
    edges: HashMap<(u32, u32), Vec<usize>>,
    /// The triangles round each vertex.
    around: Vec<Vec<usize>>,
}

impl CarriedMesh {
    pub fn new(vertices: Vec<ContactPoint>, triangles: Vec<[u32; 3]>) -> Self {
        let mut edges: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        let mut around = vec![Vec::new(); vertices.len()];
        for (index, triangle) in triangles.iter().enumerate() {
            for corner in 0..3 {
                let (a, b) = (triangle[corner], triangle[(corner + 1) % 3]);
                edges.entry((a.min(b), a.max(b))).or_default().push(index);
                if let Some(list) = around.get_mut(a as usize) {
                    list.push(index);
                }
            }
        }
        Self {
            vertices,
            triangles,
            edges,
            around,
        }
    }

    /// The surface with the system's nodes at `x`, ready for closest-point
    /// queries; `None` where it cannot be built (no triangles).
    fn place(&self, x: &[Vector3<f64>]) -> Option<Placed> {
        let positions: Vec<Vector3<f64>> = self
            .vertices
            .iter()
            .map(|vertex| vertex.position(x))
            .collect();
        let mesh = TriangleMesh::new(positions.clone(), self.triangles.clone()).ok()?;
        let tree = Bvh::build(&mesh).ok()?;
        let normals = self
            .triangles
            .iter()
            .map(|triangle| {
                let [a, b, c] = triangle.map(|v| positions[v as usize]);
                (b - a)
                    .cross(&(c - a))
                    .try_normalize(0.0)
                    .unwrap_or_else(Vector3::zeros)
            })
            .collect();
        Some(Placed {
            positions,
            normals,
            tree,
        })
    }

    /// The outward normal used to read the side of a point whose closest
    /// point on triangle `triangle` has barycentric weights `weights`; see
    /// the module description.
    fn side_normal(&self, placed: &Placed, triangle: usize, weights: [f64; 3]) -> Vector3<f64> {
        let corners = self.triangles[triangle];
        let on: Vec<usize> = (0..3).filter(|&k| weights[k] > ON_FEATURE).collect();
        match on.as_slice() {
            [a, b] => {
                let (p, q) = (corners[*a], corners[*b]);
                self.edges
                    .get(&(p.min(q), p.max(q)))
                    .map_or(placed.normals[triangle], |faces| {
                        faces.iter().map(|&face| placed.normals[face]).sum()
                    })
            }
            [a] => {
                let vertex = corners[*a];
                self.around
                    .get(vertex as usize)
                    .map_or(placed.normals[triangle], |faces| {
                        faces
                            .iter()
                            .map(|&face| {
                                placed.normals[face]
                                    * corner_angle(&placed.positions, self.triangles[face], vertex)
                            })
                            .sum()
                    })
            }
            _ => placed.normals[triangle],
        }
    }
}

/// The angle of triangle `triangle` at its corner `vertex`.
fn corner_angle(positions: &[Vector3<f64>], triangle: [u32; 3], vertex: u32) -> f64 {
    let Some(at) = triangle.iter().position(|&v| v == vertex) else {
        return 0.0;
    };
    let here = positions[vertex as usize];
    let u = positions[triangle[(at + 1) % 3] as usize] - here;
    let v = positions[triangle[(at + 2) % 3] as usize] - here;
    u.angle(&v)
}

/// The other body's surface in one shape.
struct Placed {
    positions: Vec<Vector3<f64>>,
    normals: Vec<Vector3<f64>>,
    tree: Bvh,
}

/// Penalty contact between the surface points of one body and the deformed
/// triangles of another; see the module description. An [`EnergyTerm`].
#[derive(Clone, Copy, Debug)]
pub struct MeshContact<'a> {
    pub surface: &'a ContactSurface,
    pub other: &'a CarriedMesh,
    pub settings: ContactSettings,
    /// Points further than this from the other body's surface, on either
    /// side, are not looked at, in metres.
    pub reach: f64,
}

/// One of A's points inside B: its depth and the gradient of the gap with
/// respect to every node it depends on.
struct Hit {
    index: usize,
    /// Penetration beyond the offset, in metres.
    depth: f64,
    /// The gap with the offset, negative.
    gap: f64,
    /// Gradient of the gap with respect to A's point.
    normal: Vector3<f64>,
    nodes: Vec<(usize, Vector3<f64>)>,
}

/// What A's points do to B.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshLoad {
    /// Total force A's surface points exert on B, in newtons.
    pub force: Vector3<f64>,
    /// Deepest penetration beyond the offset, in metres.
    pub deepest: f64,
    pub touching: usize,
}

impl MeshContact<'_> {
    /// The signed distance of `point` from the other body's surface with its
    /// nodes at `x`, negative inside; `None` beyond the reach.
    pub fn distance(&self, x: &[Vector3<f64>], point: &Vector3<f64>) -> Option<f64> {
        let placed = self.other.place(x)?;
        self.signed(&placed, point).map(|(value, ..)| value)
    }

    /// The signed distance at `point`, its unit gradient, and the triangle
    /// and barycentric weights of the closest point.
    fn signed(
        &self,
        placed: &Placed,
        point: &Vector3<f64>,
    ) -> Option<(f64, Vector3<f64>, usize, [f64; 3])> {
        let found = placed.tree.closest_point_within(point, self.reach)?;
        let side = self
            .other
            .side_normal(placed, found.triangle, found.barycentric);
        let offset = point - found.point;
        let inside = offset.dot(&side) < 0.0;
        let sign = if inside { -1.0 } else { 1.0 };
        let direction = offset.try_normalize(1e-12).map_or_else(
            || side.try_normalize(0.0).unwrap_or_else(Vector3::zeros),
            |unit| unit * sign,
        );
        Some((
            sign * found.distance,
            direction,
            found.triangle,
            found.barycentric,
        ))
    }

    fn hits(&self, x: &[Vector3<f64>], offset: f64) -> Result<Vec<Hit>, SolidError> {
        let largest = self
            .surface
            .points
            .iter()
            .flat_map(|point| point.nodes)
            .chain(self.other.vertices.iter().flat_map(|vertex| vertex.nodes))
            .max()
            .map_or(0, |node| node + 1);
        if x.len() < largest {
            return Err(SolidError::WrongLength {
                expected: largest,
                found: x.len(),
            });
        }
        let Some(placed) = self.other.place(x) else {
            return Ok(Vec::new());
        };
        let mut hits = Vec::new();
        for (index, point) in self.surface.points.iter().enumerate() {
            let Some((value, normal, triangle, weights)) = self.signed(&placed, &point.position(x))
            else {
                continue;
            };
            let gap = value + offset;
            if gap >= 0.0 {
                continue;
            }
            let mut nodes: HashMap<usize, Vector3<f64>> = HashMap::new();
            for (node, weight) in point.nodes.iter().zip(&point.weights) {
                *nodes.entry(*node).or_insert_with(Vector3::zeros) += normal * *weight;
            }
            for (corner, share) in self.other.triangles[triangle].iter().zip(weights) {
                let carried = &self.other.vertices[*corner as usize];
                for (node, weight) in carried.nodes.iter().zip(&carried.weights) {
                    *nodes.entry(*node).or_insert_with(Vector3::zeros) -= normal * (share * weight);
                }
            }
            let mut nodes: Vec<(usize, Vector3<f64>)> = nodes.into_iter().collect();
            nodes.sort_unstable_by_key(|(node, _)| *node);
            hits.push(Hit {
                index,
                depth: -gap,
                gap,
                normal,
                nodes,
            });
        }
        Ok(hits)
    }

    /// The force A's points exert on B in shape `x`, and how deep they are.
    pub fn load(&self, x: &[Vector3<f64>]) -> Result<MeshLoad, SolidError> {
        let mut load = MeshLoad {
            force: Vector3::zeros(),
            deepest: 0.0,
            touching: 0,
        };
        for hit in self.hits(x, self.settings.offset)? {
            let scale = self.settings.stiffness * self.surface.points[hit.index].area;
            load.force += hit.normal * (scale * hit.gap);
            load.deepest = load.deepest.max(hit.depth);
            load.touching += 1;
        }
        Ok(load)
    }

    /// Deepest penetration of any of A's points into B, ignoring the
    /// offset, in metres.
    pub fn deepest_penetration(&self, x: &[Vector3<f64>]) -> Result<f64, SolidError> {
        Ok(self
            .hits(x, 0.0)?
            .iter()
            .map(|hit| hit.depth)
            .fold(0.0, f64::max))
    }
}

impl EnergyTerm for MeshContact<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        for hit in self.hits(x, self.settings.offset)? {
            let scale = self.settings.stiffness * self.surface.points[hit.index].area;
            energy += 0.5 * scale * hit.gap * hit.gap;
            for (node, slope) in &hit.nodes {
                gradient[*node] += slope * (scale * hit.gap);
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                for (row, row_slope) in &hit.nodes {
                    for (column, column_slope) in &hit.nodes {
                        let block: Matrix3<f64> = row_slope * column_slope.transpose() * scale;
                        matrix.add(*row, *column, &block);
                    }
                }
            }
        }
        Ok(energy)
    }
}
