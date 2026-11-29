//! Contact between two deformable bodies against a smooth surface
//! reconstructed from the other body's deformed surface.
//!
//! # Why
//!
//! [`super::contact::BodyContact`] reads the depth of a point of body A in
//! body B by pulling the point back through the deformed cube of B that
//! holds it. The value is continuous from one cube of B to the next, but its
//! slope is not: it is the reference distance's gradient turned by the cube's
//! deformation gradient, and neighbouring cubes deform differently. A point
//! sliding along B therefore feels a jump in the contact force wherever it
//! crosses a face between two of B's cubes. A balance can then lie on such a
//! face with force left over on both sides, and a search cannot bring it
//! below the jump (`tests/tissue_surface_contact.rs` measures the jumps).
//!
//! # The surface
//!
//! Here B is represented by its deformed surface as drawn: the centres `cⱼ`
//! and unit normals `nⱼ` of its triangles, each triangle's vertices carried
//! by B's lattice. The signed distance of a point `x` from B is read from
//! an implicit surface of the moving-least-squares kind (Shen, O'Brien and
//! Shewchuk 2004, *Interpolating and approximating implicit surfaces from
//! polygon soup*, ACM Trans. Graph. 23(3); Kolluri 2008, *Provably good
//! moving least squares*, ACM Trans. Algorithms 4(2); `shen2004-imls`,
//! `kolluri2008-mls`; neither was read for this code, which is held by its
//! own tests), in the mean-plane form of the point-set surfaces of Adamson
//! and Alexa (*Approximating bounded, non-orientable surfaces from points*,
//! SMI 2004, Section 3, read in full; `adamson-alexa-2004`): the distance
//! from a plane through a weighted mean of the samples. Their normal is the
//! direction of least weighted covariance of the samples; here it is the
//! weighted mean of the triangles' own normals, a choice of this module
//! (their Section 8 allows any normal that is smooth in the input):
//!
//! ```text
//! f(x) = n̄(x)·(x − ā(x)),   ā = Σⱼ θⱼ cⱼ / Σⱼ θⱼ,   n̄ = Σⱼ θⱼ nⱼ / |Σⱼ θⱼ nⱼ|,
//! θⱼ = aⱼ (1 − |x − cⱼ|²/R²)³ for |x − cⱼ| < R
//! ```
//!
//! the distance from the plane through the weighted mean of the nearby
//! triangle centres, square to their weighted mean normal, with `aⱼ` the
//! triangle's reference area and `R` the radius of the weights. (The plain
//! weighted mean of the distances from each triangle's plane,
//! `Σ θⱼ (x − cⱼ)·nⱼ / Σ θⱼ`, was tried first: it ties the depth to the
//! tilt of every triangle within the radius by the distance along the
//! surface, so the force on the other body's nodes is many times the force
//! on the point and the search for the three heads of triceps could not
//! settle; with the mean plane those tangential distances cancel.)
//! The weight is a polynomial cut off smoothly at `R` (its value, slope and
//! second derivative vanish there), so that only nearby triangles are summed
//! and `f` keeps continuous derivatives in `x` and in B's node positions.
//! `f` is negative inside B. It reproduces a flat surface exactly; on a
//! convex surface of radius of curvature `ρ` the mean plane lies inside by
//! about `⟨r²⟩ / (2ρ)` (`⟨r²⟩ = R²/5` for this weight), so a point may sink
//! that far into B before it is pushed: 0.3 mm for `R` = 7 mm and
//! `ρ` = 15 mm. That is a construction of this method.
//!
//! Where few triangle centres are within `R` (a point deep inside, or
//! beside a rim) the weighted mean rests on a few distant triangles, and
//! where the last one leaves the radius it would stop at once. The contact
//! is therefore faded out smoothly as the sum of the weights falls below
//! [`FULL_SUPPORT`] of what a point on a flat surface has: the penalty acts
//! on `g √χ`, with `χ` going from 1 to 0 by `3t² − 2t³`. On a flat face the
//! fade begins 0.57 `R` deep; `R` must be chosen well above the deepest
//! overlap to be removed.
//!
//! # Energy and forces
//!
//! The energy is the penalty of [`super::contact`], `½ k A g²` for a gap
//! `g = f + offset < 0`. Its gradient is exact, with respect to A's point
//! and to every node of B that carries a vertex of a triangle within `R`:
//! through the centres and through the normals. Because `f` does not change
//! when both bodies move or turn rigidly together, action equals reaction
//! and no net moment is created, to rounding. The stiffness given to the
//! search is the Gauss–Newton part, `k A ∇g ∇gᵀ`, over every node the
//! gap depends on, for both kinds of curvature. It leaves out `k A g ∇∇g`,
//! which is small where the penetration is small, so the search converges
//! more slowly than with the exact second derivative but never meets
//! negative curvature from contact. (Lumping B's part of the gradient onto
//! the nodes of one vertex, to couple fewer nodes, was tried: the search
//! for the three heads of triceps then took steps cut to a thirtieth and
//! did not settle in ten minutes, where with every node it settled in
//! three.)

use std::collections::HashMap;

use nalgebra::{Matrix3, Vector3};

use super::contact::{ContactPoint, ContactSettings, ContactSurface};
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// The surface of the body that is pressed on: its vertices as the system's
/// nodes carry them and its triangles.
#[derive(Clone, Copy, Debug)]
pub struct CarriedSurface<'a> {
    /// Each vertex: the eight nodes that carry it and their weights (the
    /// area is not used).
    pub vertices: &'a [ContactPoint],
    /// Triangles taking part, by vertex index, outward by the right-hand
    /// rule.
    pub triangles: &'a [[u32; 3]],
    /// Reference area of each triangle, in square metres: the weight it has
    /// in the reconstruction.
    pub areas: &'a [f64],
    /// Radius of the weights, in metres.
    pub radius: f64,
}

/// Penalty contact between the surface points of one body and the smooth
/// surface of another; see the module description. An [`EnergyTerm`].
#[derive(Clone, Debug)]
pub struct SurfaceContact<'a> {
    pub surface: &'a ContactSurface,
    pub other: CarriedSurface<'a>,
    pub settings: ContactSettings,
}

/// The other body's triangles in one shape: centres, unit normals, the
/// length of the unscaled normal and the two edges, sorted into buckets.
struct Placed {
    centres: Vec<Vector3<f64>>,
    normals: Vec<Vector3<f64>>,
    lengths: Vec<f64>,
    edges: Vec<(Vector3<f64>, Vector3<f64>)>,
    buckets: HashMap<[i64; 3], Vec<usize>>,
}

/// The signed distance from the reconstructed surface at one point, and its
/// derivatives: with respect to the point, and with respect to each vertex
/// of the other body that it depends on.
pub struct SurfaceDistance {
    pub value: f64,
    pub gradient: Vector3<f64>,
    /// Derivative of the value with respect to each vertex's position.
    pub vertices: Vec<(usize, Vector3<f64>)>,
    /// How well the point is supported by triangles: the sum of the
    /// weights over [`FULL_SUPPORT`] of what a point on a flat surface has,
    /// and its derivatives with respect to the point and to each vertex.
    pub support: f64,
    pub support_gradient: Vector3<f64>,
    pub support_vertices: Vec<(usize, Vector3<f64>)>,
}

/// The share of a flat surface's sum of weights, `π R² / 4`, at and above
/// which a point counts as fully supported. On a flat face the sum falls
/// as `(1 − d²/R²)⁴` with the depth `d`; a fifth of it is reached 0.57 R
/// deep. Below it the contact fades out smoothly ([`fade`]), so that the
/// energy stays continuous where the last triangle centre leaves the radius
/// and the weighted mean rests on a few distant triangles.
pub const FULL_SUPPORT: f64 = 0.2;

/// `3 t² − 2 t³` between 0 and 1, 0 below and 1 above, with its slope: the
/// factor by which the contact of a point with support `t` is weighted.
pub fn fade(t: f64) -> (f64, f64) {
    if t <= 0.0 {
        (0.0, 0.0)
    } else if t >= 1.0 {
        (1.0, 0.0)
    } else {
        (t * t * (3.0 - 2.0 * t), 6.0 * t * (1.0 - t))
    }
}

impl CarriedSurface<'_> {
    fn place(&self, x: &[Vector3<f64>]) -> Placed {
        let position = |vertex: u32| self.vertices[vertex as usize].position(x);
        let count = self.triangles.len();
        let mut placed = Placed {
            centres: Vec::with_capacity(count),
            normals: Vec::with_capacity(count),
            lengths: Vec::with_capacity(count),
            edges: Vec::with_capacity(count),
            buckets: HashMap::new(),
        };
        for (index, triangle) in self.triangles.iter().enumerate() {
            let [a, b, c] = triangle.map(position);
            let (e1, e2) = (b - a, c - a);
            let m = e1.cross(&e2);
            let length = m.norm();
            let centre = (a + b + c) / 3.0;
            placed.centres.push(centre);
            placed.normals.push(if length > 0.0 {
                m / length
            } else {
                Vector3::zeros()
            });
            placed.lengths.push(length);
            placed.edges.push((e1, e2));
            placed
                .buckets
                .entry(self.bucket(&centre))
                .or_default()
                .push(index);
        }
        placed
    }

    fn bucket(&self, point: &Vector3<f64>) -> [i64; 3] {
        [0, 1, 2].map(|axis| (point[axis] / self.radius).floor() as i64)
    }

    /// The reconstructed signed distance at `point` with the other body's
    /// nodes at `x`; `None` where no triangle centre is within the radius.
    pub fn distance(&self, x: &[Vector3<f64>], point: &Vector3<f64>) -> Option<SurfaceDistance> {
        self.distance_in(&self.place(x), point)
    }

    fn distance_in(&self, placed: &Placed, point: &Vector3<f64>) -> Option<SurfaceDistance> {
        let r2 = self.radius * self.radius;
        let home = self.bucket(point);
        // Each triangle near the point: its index, weight and ∇θ.
        let mut near: Vec<(usize, f64, Vector3<f64>)> = Vec::new();
        let mut sum = 0.0;
        let mut centre_sum = Vector3::zeros();
        let mut normal_sum = Vector3::zeros();
        for dz in -1..=1 {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let key = [home[0] + dx, home[1] + dy, home[2] + dz];
                    let Some(list) = placed.buckets.get(&key) else {
                        continue;
                    };
                    for &index in list {
                        if placed.lengths[index] <= 0.0 {
                            continue;
                        }
                        let offset = point - placed.centres[index];
                        let q = offset.norm_squared() / r2;
                        if q >= 1.0 {
                            continue;
                        }
                        let area = self.areas[index];
                        let theta = area * (1.0 - q).powi(3);
                        let slope = offset * (-6.0 * area * (1.0 - q).powi(2) / r2);
                        sum += theta;
                        centre_sum += placed.centres[index] * theta;
                        normal_sum += placed.normals[index] * theta;
                        near.push((index, theta, slope));
                    }
                }
            }
        }
        let length = normal_sum.norm();
        if sum <= 0.0 || length <= 0.0 {
            return None;
        }
        // f = n̄ · (x − ā): ā the weighted mean of the centres, n̄ the
        // weighted mean of the normals made unit.
        let mean = centre_sum / sum;
        let normal = normal_sum / length;
        let from_mean = point - mean;
        let value = normal.dot(&from_mean);
        // w = (I − n̄ n̄ᵀ)(x − ā) / |Σ θ n|: the derivative of f with respect
        // to the sum of weighted normals.
        let w = (from_mean - normal * value) / length;
        let full = FULL_SUPPORT * std::f64::consts::PI * r2 / 4.0;
        let mut gradient = normal;
        let mut support_gradient = Vector3::zeros();
        let mut vertices: Vec<(usize, Vector3<f64>)> = Vec::with_capacity(3 * near.len());
        let mut support_vertices: Vec<(usize, Vector3<f64>)> = Vec::with_capacity(3 * near.len());
        for (index, theta, slope) in near {
            let own = placed.normals[index];
            // How f changes with this triangle's weight.
            let by_weight = own.dot(&w) - (placed.centres[index] - mean).dot(&normal) / sum;
            gradient += slope * by_weight;
            support_gradient += slope / full;
            // With respect to the centre: through the weight (∇_c θ = −∇θ)
            // and through the mean centre.
            let by_centre = (-slope * by_weight - normal * (theta / sum)) / 3.0;
            // With respect to the unit normal, then the unscaled one.
            let by_normal = w * theta;
            let turn = (by_normal - own * own.dot(&by_normal)) / placed.lengths[index];
            let (e1, e2) = placed.edges[index];
            let by_e1 = e2.cross(&turn);
            let by_e2 = turn.cross(&e1);
            let [a, b, c] = self.triangles[index].map(|v| v as usize);
            vertices.push((a, by_centre - by_e1 - by_e2));
            vertices.push((b, by_centre + by_e1));
            vertices.push((c, by_centre + by_e2));
            let support_by_centre = -slope / (3.0 * full);
            for vertex in [a, b, c] {
                support_vertices.push((vertex, support_by_centre));
            }
        }
        Some(SurfaceDistance {
            value,
            gradient,
            vertices,
            support: sum / full,
            support_gradient,
            support_vertices,
        })
    }
}

/// One of A's points inside B: the gap and its gradient with respect to
/// every node it depends on.
struct Hit {
    index: usize,
    /// Penetration beyond the offset, in metres.
    depth: f64,
    /// The gap faded by the support, `g √χ(t)`: the energy is `½ k A` times
    /// its square.
    gap: f64,
    /// Gradient of the gap with respect to the position of A's point.
    normal: Vector3<f64>,
    nodes: Vec<(usize, Vector3<f64>)>,
}

/// What A's points do to B.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceLoad {
    /// Total force A's surface points exert on B, in newtons.
    pub force: Vector3<f64>,
    /// Deepest penetration beyond the offset, in metres.
    pub deepest: f64,
    pub touching: usize,
}

impl SurfaceContact<'_> {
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
        let placed = self.other.place(x);
        let mut hits = Vec::new();
        for (index, point) in self.surface.points.iter().enumerate() {
            let Some(found) = self.other.distance_in(&placed, &point.position(x)) else {
                continue;
            };
            let gap = found.value + offset;
            let (chi, chi_slope) = fade(found.support);
            if gap >= 0.0 || chi <= 0.0 {
                continue;
            }
            // h = g √χ(t): ∇h = √χ ∇g + g χ'/(2√χ) ∇t.
            let root = chi.sqrt();
            let by_support = gap * chi_slope / (2.0 * root);
            let by_point = found.gradient * root + found.support_gradient * by_support;
            let mut nodes: HashMap<usize, Vector3<f64>> = HashMap::new();
            for (node, weight) in point.nodes.iter().zip(&point.weights) {
                *nodes.entry(*node).or_insert_with(Vector3::zeros) += by_point * *weight;
            }
            let other = found
                .vertices
                .iter()
                .map(|(vertex, by)| (*vertex, by * root))
                .chain(
                    found
                        .support_vertices
                        .iter()
                        .map(|(vertex, by)| (*vertex, by * by_support)),
                );
            for (vertex, by_vertex) in other {
                let carried = &self.other.vertices[vertex];
                for (node, weight) in carried.nodes.iter().zip(&carried.weights) {
                    *nodes.entry(*node).or_insert_with(Vector3::zeros) += by_vertex * *weight;
                }
            }
            let mut nodes: Vec<(usize, Vector3<f64>)> = nodes.into_iter().collect();
            nodes.sort_unstable_by_key(|(node, _)| *node);
            hits.push(Hit {
                index,
                depth: -gap,
                gap: gap * root,
                normal: by_point,
                nodes,
            });
        }
        Ok(hits)
    }

    /// The force A's points exert on B in shape `x`, and how deep they are.
    pub fn load(&self, x: &[Vector3<f64>]) -> Result<SurfaceLoad, SolidError> {
        let mut load = SurfaceLoad {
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

impl EnergyTerm for SurfaceContact<'_> {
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
