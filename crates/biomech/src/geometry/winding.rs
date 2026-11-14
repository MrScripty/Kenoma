//! The generalized winding number: how many times a surface wraps around a
//! point.
//!
//! For a closed, outward-oriented mesh the winding number is 1 at every point
//! inside and 0 at every point outside. Jacobson, Kavan & Sorkine-Hornung
//! (2013), "Robust inside-outside segmentation using generalized winding
//! numbers", *ACM Trans. Graph.* 32(4):33, observed that the same sum still
//! makes sense for a mesh with holes, repeated vertices or stray triangles:
//! it is then a smooth function that stays near 1 deep inside, near 0 far
//! outside, and passes through intermediate values only close to the defects.
//! Calling a point inside when the number exceeds one half is therefore a
//! test that keeps working on imperfect meshes.
//!
//! The winding number is the solid angle the surface subtends at the point,
//! divided by 4π, with each triangle counted positive when the point is on
//! its back side. The sum over all triangles is exact but costs one term per
//! triangle. [`WindingTree`] answers the same question from a hierarchy,
//! replacing each far-away cluster of triangles by the first three terms of
//! its far-field series (Barill, Dickson, Schmidt, Levin & Jacobson 2018,
//! "Fast winding numbers for soups and clouds", *ACM Trans. Graph.*
//! 37(4):43).

use std::f64::consts::PI;

use nalgebra::{Matrix3, Vector3};

use super::bvh::{Bvh, BvhError};
use super::mesh::TriangleMesh;

/// Default for the separation ratio of a [`WindingTree`].
///
/// At this ratio the tree's answer has stayed within 0.01 of the exact sum
/// in every case measured: spheres, a torus, a cube, a cylinder, an open
/// shell, and the atlas humerus both as shipped and refined to 136,000
/// triangles, at points spread through and around each mesh and at points
/// just off its surface. The largest error seen was 0.0075 and the mean
/// error 0.002. For a closed mesh, whose winding number is a whole number,
/// an error of that size cannot change the answer to "is this point
/// inside?". For an open mesh it can change it only in a thin layer around
/// the surface that the winding number draws across each hole. The checks
/// are in `tests/geometry.rs`; the one on the refined humerus is part of
/// the measurement there that runs on request.
pub const DEFAULT_SEPARATION: f64 = 2.0;

/// Why a winding tree could not be built.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum WindingError {
    #[error("the separation ratio must be a finite number above 1, not {0}")]
    InvalidSeparation(f64),
    #[error(transparent)]
    Mesh(#[from] BvhError),
}

/// Solid angle that triangle `a`, `b`, `c` subtends at `point`, in
/// steradians: positive when the triangle's normal points away from the
/// point, negative when it points towards it.
///
/// This is the formula of Van Oosterom & Strackee (1983), "The solid angle
/// of a plane triangle", *IEEE Trans. Biomed. Eng.* BME-30(2):125–126, which
/// needs one arctangent and stays accurate for thin and distant triangles.
/// At a point on the triangle itself the angle jumps between −2π and 2π; the
/// value returned there is one of the two, or zero on the rim.
pub fn solid_angle(
    point: &Vector3<f64>,
    a: &Vector3<f64>,
    b: &Vector3<f64>,
    c: &Vector3<f64>,
) -> f64 {
    let (a, b, c) = (a - point, b - point, c - point);
    let (la, lb, lc) = (a.norm(), b.norm(), c.norm());
    let numerator = a.dot(&b.cross(&c));
    let denominator = la * lb * lc + a.dot(&b) * lc + b.dot(&c) * la + c.dot(&a) * lb;
    2.0 * numerator.atan2(denominator)
}

/// The winding number of the mesh at `point`, summed over every triangle.
pub fn winding_number(mesh: &TriangleMesh, point: &Vector3<f64>) -> f64 {
    let total: f64 = (0..mesh.triangles().len())
        .map(|index| {
            let [a, b, c] = mesh.triangle(index);
            solid_angle(point, &a, &b, &c)
        })
        .sum();
    total / (4.0 * PI)
}

/// Whether `point` is inside the mesh: its winding number exceeds one half.
/// The mesh must be outward-oriented; an inside-out mesh has winding number
/// −1 inside and nothing counts as inside it.
pub fn inside(mesh: &TriangleMesh, point: &Vector3<f64>) -> bool {
    winding_number(mesh, point) > 0.5
}

/// What a cluster of triangles looks like from far away: the leading terms
/// of the series for its solid angle in powers of (cluster size)/(distance).
#[derive(Clone, Debug, PartialEq)]
struct Cluster {
    /// Area-weighted mean of the triangle centroids. Offsets below are
    /// measured from here.
    centre: Vector3<f64>,
    /// Squared distance from `centre` beyond which the series is used.
    far: f64,
    /// Sum over triangles of area times unit normal.
    dipole: Vector3<f64>,
    /// Sum over triangles of the unit normal times the transposed integral
    /// of the offset over the triangle.
    first: Matrix3<f64>,
    /// For each axis `i`, the sum over triangles of component `i` of the unit
    /// normal times the integral of offset times transposed offset over the
    /// triangle; symmetric, stored as `[xx, yy, zz, xy, xz, yz]`.
    second: [[f64; 6]; 3],
    /// The part of `second` that meets the distance linearly: with
    /// `T[i][j][k]` for `second`, component `k` is the sum over `j` of
    /// `2 T[j][j][k] + T[k][j][j]`.
    second_traces: Vector3<f64>,
}

/// `[xx, yy, zz, xy, xz, yz]` of the symmetric matrix `v vᵀ`.
fn outer_square(v: &Vector3<f64>) -> [f64; 6] {
    [
        v.x * v.x,
        v.y * v.y,
        v.z * v.z,
        v.x * v.y,
        v.x * v.z,
        v.y * v.z,
    ]
}

impl Cluster {
    fn of(corners: &[[Vector3<f64>; 3]], fallback_centre: Vector3<f64>, separation: f64) -> Self {
        let area_normal = |[a, b, c]: &[Vector3<f64>; 3]| (b - a).cross(&(c - a)) * 0.5;

        let mut area = 0.0;
        let mut weighted_centroid = Vector3::zeros();
        for triangle @ [a, b, c] in corners {
            let triangle_area = area_normal(triangle).norm();
            area += triangle_area;
            weighted_centroid += (a + b + c) / 3.0 * triangle_area;
        }
        let centre = if area > 0.0 {
            weighted_centroid / area
        } else {
            fallback_centre
        };

        let mut dipole = Vector3::zeros();
        let mut first = Matrix3::zeros();
        let mut second = [[0.0; 6]; 3];
        let mut radius_squared: f64 = 0.0;
        for triangle in corners {
            let normal = area_normal(triangle);
            let [a, b, c] = triangle.map(|corner| corner - centre);
            let sum = a + b + c;
            dipole += normal;
            // The integral of the offset over a triangle is its area times
            // the offset of its centroid.
            first += normal * (sum / 3.0).transpose();
            // The integral of x xᵀ over a triangle with corners a, b, c is
            // area / 12 times (a aᵀ + b bᵀ + c cᵀ + s sᵀ), s = a + b + c.
            let squares = [a, b, c, sum].map(|v| outer_square(&v));
            for axis in 0..3 {
                for entry in 0..6 {
                    let moment: f64 = squares.iter().map(|square| square[entry]).sum();
                    second[axis][entry] += normal[axis] * moment / 12.0;
                }
            }
            for corner in [a, b, c] {
                radius_squared = radius_squared.max(corner.norm_squared());
            }
        }
        let [x, y, z] = second;
        // Entries of `[xx, yy, zz, xy, xz, yz]` that hold T[j][j][k] for each k.
        let diagonal_in = Vector3::new(x[0] + y[3] + z[4], x[3] + y[1] + z[5], x[4] + y[5] + z[2]);
        let traces = Vector3::new(x[0] + x[1] + x[2], y[0] + y[1] + y[2], z[0] + z[1] + z[2]);
        Self {
            centre,
            far: separation * separation * radius_squared,
            dipole,
            first,
            second,
            second_traces: diagonal_in * 2.0 + traces,
        }
    }

    /// Solid angle of the cluster seen from a point at `offset` from its
    /// centre (pointing from the point to the centre), `distance_squared`
    /// being the squared length of `offset`.
    ///
    /// The solid angle of a small patch with area-normal `n` at offset `y`
    /// from the point is `n · f(y)` with `f(y) = y / |y|³`. Writing
    /// `y = R + x`, with `R` the offset of the cluster centre and `x` the
    /// position within the cluster, and expanding `f` to second order in `x`
    /// gives three terms whose coefficients are integrals over the triangles
    /// that can be taken in closed form (the first three terms of the series
    /// in Barill et al. 2018):
    ///
    /// - `f(R) = R / d³`, against the summed area-normals;
    /// - `∂f_i/∂y_j = δ_ij / d³ − 3 R_i R_j / d⁵`, against `first`;
    /// - `½ ∂²f_i/∂y_j∂y_k = ½ (−3 (δ_ij R_k + δ_ik R_j + δ_jk R_i) / d⁵
    ///   + 15 R_i R_j R_k / d⁷)`, against `second`.
    fn solid_angle(&self, offset: &Vector3<f64>, distance_squared: f64) -> f64 {
        let r = offset;
        let d3 = distance_squared * distance_squared.sqrt();
        let d5 = d3 * distance_squared;
        let d7 = d5 * distance_squared;

        let zeroth = self.dipole.dot(r) / d3;
        let first = self.first.trace() / d3 - 3.0 * r.dot(&(self.first * r)) / d5;

        let rr = outer_square(r);
        // Rᵀ S R for each of the three symmetric matrices, then against R.
        let cubic: f64 = (0..3)
            .map(|axis| {
                let s = &self.second[axis];
                let quadratic = s[0] * rr[0]
                    + s[1] * rr[1]
                    + s[2] * rr[2]
                    + 2.0 * (s[3] * rr[3] + s[4] * rr[4] + s[5] * rr[5]);
                r[axis] * quadratic
            })
            .sum();
        let second = 0.5 * (-3.0 * self.second_traces.dot(r) / d5 + 15.0 * cubic / d7);

        zeroth + first + second
    }
}

/// A hierarchy that evaluates winding numbers quickly.
///
/// Triangles near the query point are summed exactly. A cluster of triangles
/// is replaced by its far-field expansion when the query point is further
/// from the cluster's centre than `separation` times the cluster's radius.
/// A larger ratio is more accurate and slower. Measured, the largest error
/// falls roughly with the fourth power of the ratio (0.007 at 2, 0.0014 at
/// 3, 0.0004 at 4) while the time per query grows roughly with its square.
/// The ratio must exceed 1 for the series to be valid at all.
#[derive(Clone, Debug, PartialEq)]
pub struct WindingTree {
    bvh: Bvh,
    /// One summary per node of `bvh`.
    clusters: Vec<Cluster>,
}

impl WindingTree {
    /// A tree with the [`DEFAULT_SEPARATION`].
    pub fn new(mesh: &TriangleMesh) -> Result<Self, BvhError> {
        Ok(Self::over(Bvh::build(mesh)?, DEFAULT_SEPARATION))
    }

    /// A tree with a chosen accuracy; see the type's description.
    pub fn with_separation(mesh: &TriangleMesh, separation: f64) -> Result<Self, WindingError> {
        if !separation.is_finite() || separation <= 1.0 {
            return Err(WindingError::InvalidSeparation(separation));
        }
        Ok(Self::over(Bvh::build(mesh)?, separation))
    }

    fn over(bvh: Bvh, separation: f64) -> Self {
        let clusters = bvh
            .nodes
            .iter()
            .map(|node| Cluster::of(&bvh.corners[node.range()], node.bounds.centre(), separation))
            .collect();
        Self { bvh, clusters }
    }

    /// The box hierarchy the tree is built on, for distance queries against
    /// the same mesh.
    pub fn bvh(&self) -> &Bvh {
        &self.bvh
    }

    /// The winding number of the mesh at `point`, approximately.
    pub fn winding_number(&self, point: &Vector3<f64>) -> f64 {
        let mut total = 0.0;
        // Depth-first walk; see `bvh` for why this much room is enough.
        let mut waiting = [0_u32; 64];
        let mut depth = 1;
        while depth > 0 {
            depth -= 1;
            let index = waiting[depth] as usize;
            let cluster = &self.clusters[index];
            let offset = cluster.centre - point;
            let distance_squared = offset.norm_squared();
            let node = &self.bvh.nodes[index];
            if distance_squared > cluster.far {
                total += cluster.solid_angle(&offset, distance_squared);
            } else if node.is_leaf() {
                for [a, b, c] in &self.bvh.corners[node.range()] {
                    total += solid_angle(point, a, b, c);
                }
            } else {
                waiting[depth] = node.right;
                waiting[depth + 1] = index as u32 + 1;
                depth += 2;
            }
        }
        total / (4.0 * PI)
    }

    /// Whether `point` is inside the mesh: its winding number exceeds one
    /// half. The mesh must be outward-oriented.
    pub fn inside(&self, point: &Vector3<f64>) -> bool {
        self.winding_number(point) > 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_triangle_spanning_one_octant_subtends_an_eighth_of_the_sphere() {
        // Seen from the origin, the triangle with corners on the three
        // positive axes covers exactly the positive octant: 4π/8 steradians.
        let (x, y, z) = (Vector3::x(), Vector3::y(), Vector3::z());
        let origin = Vector3::zeros();
        assert!((solid_angle(&origin, &x, &y, &z) - PI / 2.0).abs() < 1e-15);
        // Reversing the triangle turns its normal towards the origin.
        assert!((solid_angle(&origin, &x, &z, &y) + PI / 2.0).abs() < 1e-15);
        // Distance along the corner directions does not change the angle.
        assert!(
            (solid_angle(&origin, &(x * 3.0), &(y * 0.2), &(z * 70.0)) - PI / 2.0).abs() < 1e-15
        );
    }

    #[test]
    fn a_point_on_a_triangle_or_its_rim_gets_a_finite_angle() {
        let (a, b, c) = (Vector3::zeros(), Vector3::x(), Vector3::y());
        for point in [a, (a + b) * 0.5, (a + b + c) / 3.0, b * 2.0] {
            assert!(solid_angle(&point, &a, &b, &c).is_finite());
        }
    }
}
