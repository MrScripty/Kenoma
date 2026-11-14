//! Tying a part of one body's surface to the material of another body.
//!
//! Some muscles end on another muscle, not on a bone: the short head of the
//! biceps joins the long head, whose tendon carries both. A tie holds a point
//! of the first body to the material point of the second body that lay in
//! the same place in the reference shape. Each tied point stores the energy
//!
//! ```text
//! E = ½ k A |x_a − x_b|²
//! ```
//!
//! with `x_a` the point as the first body's lattice carries it, `x_b` the
//! same reference position as the second body's lattice carries it, `A` the
//! area of surface the point stands for and `k` the tie's stiffness (stress
//! per metre of separation). Both positions are trilinear in the corners of
//! the cubes that hold the point, so the energy is quadratic in the node
//! positions: its gradient and its (constant, positive semi-definite) second
//! derivative are exact. The two bodies receive equal and opposite forces at
//! the same place, so the tie adds no net force and no net moment.
//!
//! This is a penalty, like the contact of [`super::contact`]: under a stress
//! `p` the tied surfaces separate by `p / k`.

use nalgebra::{Matrix3, Vector3};

use super::lattice::{EmbeddedPoint, Lattice};
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// One point of a body held to the material of another body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TiedPoint {
    /// The sixteen nodes involved, in the system's numbering: the corners of
    /// the first body's cube that holds the point, then the corners of the
    /// second body's cube that holds the same reference position.
    pub nodes: [usize; 16],
    /// Each node's share in the separation `x_a − x_b`: the point's weights
    /// in the first cube, then minus its weights in the second.
    pub shares: [f64; 16],
    /// Reference area of surface the point stands for, in square metres.
    pub area: f64,
}

impl TiedPoint {
    /// The point `in_first` of the body on `first` (whose first node is node
    /// `first_offset` of the system) tied to the place `in_second` of the
    /// body on `second`.
    pub fn new(
        (first, first_offset, in_first): (&Lattice, usize, &EmbeddedPoint),
        (second, second_offset, in_second): (&Lattice, usize, &EmbeddedPoint),
        area: f64,
    ) -> Self {
        let mut nodes = [0; 16];
        let mut shares = [0.0; 16];
        let (a, b) = (in_first.weights(), in_second.weights());
        for corner in 0..8 {
            nodes[corner] = first.cells()[in_first.cell].nodes[corner] + first_offset;
            shares[corner] = a[corner];
            nodes[8 + corner] = second.cells()[in_second.cell].nodes[corner] + second_offset;
            shares[8 + corner] = -b[corner];
        }
        Self {
            nodes,
            shares,
            area,
        }
    }

    /// The separation `x_a − x_b` when the system's nodes are at `x`.
    pub fn separation(&self, x: &[Vector3<f64>]) -> Vector3<f64> {
        let mut separation = Vector3::zeros();
        for (node, share) in self.nodes.iter().zip(&self.shares) {
            separation += x[*node] * *share;
        }
        separation
    }
}

/// What a tie transmits in one shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TieLoad {
    /// Total force the first body applies to the second through the tie, in
    /// newtons.
    pub force: Vector3<f64>,
    /// Largest separation of a tied point, in metres.
    pub largest_separation: f64,
}

/// A set of tied points with one stiffness; an [`EnergyTerm`] of a
/// [`super::system::System`] that holds both bodies.
#[derive(Clone, Debug, PartialEq)]
pub struct Tie {
    pub points: Vec<TiedPoint>,
    /// Stress per metre of separation, in pascals per metre.
    pub stiffness: f64,
}

impl Tie {
    /// What the tie transmits when the system's nodes are at `x`.
    pub fn load(&self, x: &[Vector3<f64>]) -> TieLoad {
        let mut load = TieLoad {
            force: Vector3::zeros(),
            largest_separation: 0.0,
        };
        for point in &self.points {
            let separation = point.separation(x);
            // The second body is pulled towards the first body's point.
            load.force += separation * (self.stiffness * point.area);
            load.largest_separation = load.largest_separation.max(separation.norm());
        }
        load
    }
}

impl EnergyTerm for Tie {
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
            let separation = point.separation(x);
            energy += 0.5 * scale * separation.norm_squared();
            for (node, share) in point.nodes.iter().zip(&point.shares) {
                gradient[*node] += separation * (scale * share);
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                for (row, row_share) in point.nodes.iter().zip(&point.shares) {
                    for (column, column_share) in point.nodes.iter().zip(&point.shares) {
                        matrix.add(
                            *row,
                            *column,
                            &(Matrix3::identity() * (scale * row_share * column_share)),
                        );
                    }
                }
            }
        }
        Ok(energy)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        // Every pair of the sixteen nodes lies in one of these four groups
        // or in one of the two cubes themselves.
        let mut groups = Vec::with_capacity(4 * self.points.len());
        for point in &self.points {
            for first_half in [0, 4] {
                for second_half in [8, 12] {
                    let mut group = [0; 8];
                    group[..4].copy_from_slice(&point.nodes[first_half..first_half + 4]);
                    group[4..].copy_from_slice(&point.nodes[second_half..second_half + 4]);
                    groups.push(group);
                }
            }
        }
        groups
    }
}
