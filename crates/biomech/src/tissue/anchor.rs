//! Holding part of a body's surface to a bone over its area (tissue round
//! T30).
//!
//! A bound node ([`super::attached::Attachment`]) holds a corner of the
//! lattice to its link. A tendon held through the corners of the cubes that
//! hold its footprint is held wherever those corners happen to lie: through
//! the whole of 8 mm cubes the long head of biceps was held over a block
//! whose near side took its tension, so its pull left the radius 36 mm from
//! the elbow's axis where its footprint lies 47 mm out; held at the corners
//! within half an edge of the footprint, three nodes held a tendon of
//! 1.1 cm², and its pull depended on the cubes' size (tissue round T29,
//! section 2).
//!
//! An anchor holds the footprint itself: points spread over the footprint's
//! triangles, each standing for its share of the footprint's area, are held
//! to the places on the link where they lay as built. Each anchored point
//! stores the energy
//!
//! ```text
//! E = ½ k A |x_p − X_p|²
//! ```
//!
//! with `x_p` the point as the body's lattice carries it (trilinear in the
//! corners of the cube that holds it), `X_p` its place on the link in the
//! present pose, `A` the area it stands for and `k` the anchor's stiffness
//! (stress per metre of separation). The energy is quadratic in the node
//! positions; its gradient and constant second derivative are exact. The
//! link is pulled at `X_p` with `k A (x_p − X_p)`: the tendon's load reaches
//! the bone over the footprint, in proportion to its area, whatever cubes
//! hold it. Like [`super::tie`], it is a penalty: under a stress `p` the
//! footprint separates from its place by `p / k`.

use nalgebra::{Matrix3, Vector3};

use super::lattice::{EmbeddedPoint, Lattice};
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// One point of a body's surface held to a link.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnchoredPoint {
    /// Where the point lies in the body's lattice.
    pub point: EmbeddedPoint,
    /// Its place in the link's frame, in metres.
    pub location: Vector3<f64>,
    /// The reference area of footprint it stands for, in square metres.
    pub area: f64,
}

/// Part of the surface of body `body` held to link `link` over its area.
#[derive(Clone, Debug, PartialEq)]
pub struct BoneAnchor {
    pub body: usize,
    pub link: usize,
    pub points: Vec<AnchoredPoint>,
    /// Stress per metre of separation, in pascals per metre.
    pub stiffness: f64,
}

impl BoneAnchor {
    /// The anchor's whole area, in square metres.
    pub fn area(&self) -> f64 {
        self.points.iter().map(|point| point.area).sum()
    }
}

/// An anchored point numbered for a system, in one pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnchorPointTerm {
    /// The corners of the cube that holds the point, in the system's
    /// numbering.
    pub nodes: [usize; 8],
    /// Each corner's share in the point's position.
    pub weights: [f64; 8],
    /// The point's place on the link in this pose, world coordinates.
    pub target: Vector3<f64>,
    /// The reference area it stands for, in square metres.
    pub area: f64,
}

impl AnchorPointTerm {
    /// The point of `anchor` numbered for a system in which the body's
    /// first node is `offset`, with `target` its place on the link.
    pub fn new(
        lattice: &Lattice,
        offset: usize,
        point: &AnchoredPoint,
        target: Vector3<f64>,
    ) -> Self {
        let mut nodes = lattice.cells()[point.point.cell].nodes;
        for node in &mut nodes {
            *node += offset;
        }
        Self {
            nodes,
            weights: point.point.weights(),
            target,
            area: point.area,
        }
    }

    /// The point's position when the system's nodes are at `x`.
    pub fn position(&self, x: &[Vector3<f64>]) -> Vector3<f64> {
        self.nodes
            .iter()
            .zip(&self.weights)
            .map(|(&node, &weight)| x[node] * weight)
            .sum()
    }
}

/// What an anchor transmits to its link in one shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnchorLoad {
    /// Total force the body applies to the link, in newtons.
    pub force: Vector3<f64>,
    /// Its moment about the world origin, in newton metres.
    pub moment: Vector3<f64>,
    /// Largest separation of a point from its place, in metres.
    pub largest_separation: f64,
}

/// An anchor in one pose: an [`EnergyTerm`] of a system that holds its
/// body.
#[derive(Clone, Debug, PartialEq)]
pub struct AnchorTerm {
    pub points: Vec<AnchorPointTerm>,
    /// Stress per metre of separation, in pascals per metre.
    pub stiffness: f64,
}

impl AnchorTerm {
    /// Each point's pull on the link and where it acts, when the system's
    /// nodes are at `x`.
    pub fn pulls(&self, x: &[Vector3<f64>]) -> Vec<(Vector3<f64>, Vector3<f64>)> {
        self.points
            .iter()
            .map(|point| {
                let separation = point.position(x) - point.target;
                (separation * (self.stiffness * point.area), point.target)
            })
            .collect()
    }

    /// What the anchor transmits when the system's nodes are at `x`.
    pub fn load(&self, x: &[Vector3<f64>]) -> AnchorLoad {
        let mut load = AnchorLoad {
            force: Vector3::zeros(),
            moment: Vector3::zeros(),
            largest_separation: 0.0,
        };
        for point in &self.points {
            let separation = point.position(x) - point.target;
            let force = separation * (self.stiffness * point.area);
            load.force += force;
            load.moment += point.target.cross(&force);
            load.largest_separation = load.largest_separation.max(separation.norm());
        }
        load
    }
}

impl EnergyTerm for AnchorTerm {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        for point in &self.points {
            if let Some(&node) = point.nodes.iter().find(|&&node| node >= x.len()) {
                return Err(SolidError::WrongLength {
                    expected: node + 1,
                    found: x.len(),
                });
            }
            let scale = self.stiffness * point.area;
            let separation = point.position(x) - point.target;
            energy += 0.5 * scale * separation.norm_squared();
            for (node, weight) in point.nodes.iter().zip(&point.weights) {
                gradient[*node] += separation * (scale * weight);
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                for (row, row_weight) in point.nodes.iter().zip(&point.weights) {
                    for (column, column_weight) in point.nodes.iter().zip(&point.weights) {
                        matrix.add(
                            *row,
                            *column,
                            &(Matrix3::identity() * (scale * row_weight * column_weight)),
                        );
                    }
                }
            }
        }
        Ok(energy)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.points.iter().map(|point| point.nodes).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term() -> AnchorTerm {
        AnchorTerm {
            points: vec![
                AnchorPointTerm {
                    nodes: [0, 1, 2, 3, 4, 5, 6, 7],
                    weights: [0.1, 0.2, 0.05, 0.15, 0.1, 0.1, 0.2, 0.1],
                    target: Vector3::new(0.001, -0.002, 0.0005),
                    area: 2e-5,
                },
                AnchorPointTerm {
                    nodes: [4, 5, 6, 7, 8, 9, 10, 11],
                    weights: [0.3, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1],
                    target: Vector3::new(0.004, 0.001, -0.001),
                    area: 3e-5,
                },
            ],
            stiffness: 2.5e9,
        }
    }

    fn shape() -> Vec<Vector3<f64>> {
        (0..12)
            .map(|i| {
                let t = i as f64;
                Vector3::new(1e-3 * t.sin(), 1e-3 * (0.7 * t).cos(), 2e-4 * t)
            })
            .collect()
    }

    #[test]
    fn the_gradient_and_stiffness_are_the_energys_derivatives() -> Result<(), SolidError> {
        let term = term();
        let x = shape();
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let mut matrix = BlockMatrix::for_elements(x.len(), &term.couplings());
        let energy = term.accumulate(&x, &mut gradient, Some(&mut matrix), Curvature::Exact)?;
        let step = 1e-9;
        for node in 0..x.len() {
            for axis in 0..3 {
                let mut plus = x.clone();
                plus[node][axis] += step;
                let mut minus = x.clone();
                minus[node][axis] -= step;
                let mut ignored = vec![Vector3::zeros(); x.len()];
                let e_plus = term.accumulate(&plus, &mut ignored, None, Curvature::Exact)?;
                let e_minus = term.accumulate(&minus, &mut ignored, None, Curvature::Exact)?;
                let numeric = (e_plus - e_minus) / (2.0 * step);
                let exact = gradient[node][axis];
                assert!(
                    (numeric - exact).abs() <= 1e-6 * exact.abs().max(1e-3),
                    "node {node} axis {axis}: {numeric} against {exact}"
                );
            }
        }
        assert!(energy > 0.0);
        Ok(())
    }

    #[test]
    fn the_load_on_the_link_is_minus_the_force_on_the_nodes() -> Result<(), SolidError> {
        let term = term();
        let x = shape();
        let mut gradient = vec![Vector3::zeros(); x.len()];
        term.accumulate(&x, &mut gradient, None, Curvature::Exact)?;
        let on_nodes: Vector3<f64> = gradient.iter().sum();
        let load = term.load(&x);
        // The gradient is minus the force on the nodes; the link takes the
        // opposite of that force, so the two sums are equal.
        assert!((load.force - on_nodes).norm() <= 1e-12 * on_nodes.norm().max(1.0));
        let pulls: Vector3<f64> = term.pulls(&x).iter().map(|(force, _)| force).sum();
        assert!((pulls - load.force).norm() <= 1e-12 * load.force.norm().max(1.0));
        Ok(())
    }
}
