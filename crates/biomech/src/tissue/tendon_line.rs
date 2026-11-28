//! A deformable muscle body whose tendon runs on as a line (lane T, stage
//! F0 of roadmap step 5; report R22b section 3.2).
//!
//! The long tendons of the forearm leave the belly at the musculotendinous
//! junction and pass through the extensor compartments or the carpal tunnel
//! to the hand. The line model already carries them there, round its wraps
//! and held points. A body that ran its own tendon to the hand would need the
//! retinacula and the tunnel as interfaces, which come later (roadmap step 6).
//! So the body ends at its junction, cut square across, and the tendon goes
//! on as a line: from the cut end, straight to the first point of the line
//! muscle's path beyond the junction (a point fixed to a bone), and from there
//! along that path to the insertion.
//!
//! **The energy.** The tendon's length is
//!
//! ```text
//! L = |x_e − a| + L_d(q)
//! ```
//!
//! with `x_e` the cut end's place (the mean of the points of the cut face,
//! each weighted by the area it stands for, carried by the body's lattice),
//! `a` the path's first point and `L_d` the path's length from `a` to the
//! insertion in the skeleton's pose `q`. Its tension is the line model's
//! tendon curve, `T = F₀ f_T(L / L_s)` (zero below slack), and it stores
//! `W = F₀ L_s ∫₁^{L/L_s} f_T` ([`crate::muscle::curves::tendon_energy`]).
//! With the pose fixed, `W` is a function of the body's nodes alone, an
//! [`EnergyTerm`] whose gradient on node `n` is `s_n T u` (`u` the unit vector
//! from `a` to `x_e`, `s_n` the node's share in `x_e`) and whose second
//! derivative is `s_n s_m (T' u uᵀ + T/|x_e − a| (I − u uᵀ))`, exact and
//! positive semi-definite for `T, T' ≥ 0`.
//!
//! **The balance.** The tendon pulls the body's cut end towards `a` with
//! `−T u`, and the skeleton with what unit tension in the path does to its
//! links ([`MusclePath::unit_tension_forces`]), times `T`, plus `T u` at `a`.
//! A straight piece pulls its two ends equally and oppositely and a wrap's
//! link feels the two tangent pulls, so the forces on the links add up to
//! `T u` and the forces on body and skeleton to nothing: action equals
//! reaction exactly (`tests/tissue_tendon_line.rs`). By virtual work the
//! joint forces are `−T ∂L/∂q` at fixed nodes, as for any energy term the
//! skeleton carries ([`super::coupled`]).
//!
//! Friction in the sheaths ([`crate::path::Sliding`]) is not applied here:
//! the tendon line is elastic and frictionless.

use nalgebra::{Matrix3, Vector3, Vector6};

use super::lattice::{EmbeddedPoint, Lattice};
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;
use crate::multibody::Kinematics;
use crate::muscle::curves::{tendon_energy, tendon_force};
use crate::path::{MusclePath, PathError};

/// The line model's tendon curve, scaled to one tendon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TendonLaw {
    /// Tension at the strain `strain_at_peak_force`, in newtons: the line
    /// muscle's greatest isometric force.
    pub peak_force: f64,
    /// Length below which the tendon carries nothing, in metres.
    pub slack_length: f64,
    /// Strain at which the tension is `peak_force`.
    pub strain_at_peak_force: f64,
}

impl TendonLaw {
    /// Tension at length `length`, and its rate of change with length.
    pub fn tension(&self, length: f64) -> (f64, f64) {
        let l = length / self.slack_length;
        if l <= 1.0 {
            return (0.0, 0.0);
        }
        let (force, slope) = tendon_force(l, self.strain_at_peak_force);
        (
            self.peak_force * force.max(0.0),
            self.peak_force * slope / self.slack_length,
        )
    }

    /// Energy stored at length `length`, in joules.
    pub fn energy(&self, length: f64) -> f64 {
        let l = (length / self.slack_length).max(1.0);
        self.peak_force * self.slack_length * tendon_energy(l, self.strain_at_peak_force)
    }
}

/// A body's tendon carried on as a line to its insertion.
#[derive(Clone, Debug, PartialEq)]
pub struct TendonLine {
    /// The body the tendon leaves.
    pub body: usize,
    /// The points of the body's cut end, each with its share in the end's
    /// place; the shares add to one.
    pub end: Vec<(EmbeddedPoint, f64)>,
    /// The tendon beyond the body: from its first point, fixed to a link,
    /// past any wraps to the insertion.
    pub path: MusclePath,
    pub law: TendonLaw,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum TendonLineError {
    #[error("a tendon line needs at least one point of the body's end")]
    NoEnd,
    #[error("the shares of a tendon line's end add to {0}, not one")]
    Shares(f64),
    #[error("the tendon line's end lies on the first point of its path")]
    EndOnPath,
    #[error(transparent)]
    Path(#[from] PathError),
}

impl TendonLine {
    /// Each node of the body's lattice with a share in the end's place, in
    /// the body's own numbering, with that share.
    pub fn node_shares(&self, lattice: &Lattice) -> Result<Vec<(usize, f64)>, TendonLineError> {
        if self.end.is_empty() {
            return Err(TendonLineError::NoEnd);
        }
        let total: f64 = self.end.iter().map(|(_, share)| share).sum();
        if (total - 1.0).abs() > 1e-9 {
            return Err(TendonLineError::Shares(total));
        }
        let mut shares: Vec<(usize, f64)> = Vec::new();
        for (point, share) in &self.end {
            let corners = &lattice.cells()[point.cell].nodes;
            for (&node, weight) in corners.iter().zip(point.weights()) {
                if weight == 0.0 {
                    continue;
                }
                match shares.iter_mut().find(|(n, _)| *n == node) {
                    Some(entry) => entry.1 += share * weight,
                    None => shares.push((node, share * weight)),
                }
            }
        }
        shares.sort_by_key(|(node, _)| *node);
        Ok(shares)
    }

    /// Where the path beyond the body begins, and its length from there to
    /// the insertion, in the pose `kinematics`.
    pub fn anchor(&self, kinematics: &Kinematics) -> Result<(Vector3<f64>, f64), TendonLineError> {
        let first = self.path.points()[0];
        let at = kinematics
            .point(first.link, &first.location)
            .map_err(PathError::from)?;
        Ok((at, self.path.length_in(kinematics)?))
    }
}

/// A tendon line in one pose, numbered for a system: an [`EnergyTerm`].
#[derive(Clone, Debug, PartialEq)]
pub struct TendonTerm {
    /// The nodes with a share in the end's place, in the system's
    /// numbering.
    pub nodes: Vec<(usize, f64)>,
    /// The path's first point, in world coordinates.
    pub anchor: Vector3<f64>,
    /// The path's length beyond its first point, in metres.
    pub beyond: f64,
    pub law: TendonLaw,
}

/// What a tendon line does in one shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TendonState {
    /// The end's place.
    pub end: Vector3<f64>,
    /// The tendon's whole length, end to insertion, in metres.
    pub length: f64,
    /// Its tension, in newtons.
    pub tension: f64,
    /// Unit vector from the path's first point to the end.
    pub direction: Vector3<f64>,
    /// Distance from the end to the path's first point, in metres.
    pub span: f64,
}

impl TendonTerm {
    /// The tendon's state when the system's nodes are at `x`.
    pub fn state(&self, x: &[Vector3<f64>]) -> Result<TendonState, SolidError> {
        let mut end = Vector3::zeros();
        for &(node, share) in &self.nodes {
            let at = x.get(node).ok_or(SolidError::WrongLength {
                expected: node + 1,
                found: x.len(),
            })?;
            end += at * share;
        }
        let offset = end - self.anchor;
        let span = offset.norm();
        let direction = if span > 0.0 {
            offset / span
        } else {
            Vector3::zeros()
        };
        let length = span + self.beyond;
        Ok(TendonState {
            end,
            length,
            tension: self.law.tension(length).0,
            direction,
            span,
        })
    }

    /// The spatial force, in link coordinates, the tendon applies to every
    /// link in the pose `kinematics` at tension `state.tension`: the path's
    /// unit-tension forces times the tension, and the pull towards the end
    /// at the path's first point.
    pub fn link_forces(
        line: &TendonLine,
        state: &TendonState,
        kinematics: &Kinematics,
    ) -> Result<Vec<Vector6<f64>>, TendonLineError> {
        let mut forces = vec![Vector6::zeros(); kinematics.link_count()];
        if state.tension == 0.0 {
            return Ok(forces);
        }
        let beyond = line.path.unit_tension_forces_in(kinematics)?;
        for (total, unit) in forces.iter_mut().zip(beyond.forces) {
            *total += unit * state.tension;
        }
        let first = line.path.points()[0];
        let anchor = kinematics
            .point(first.link, &first.location)
            .map_err(PathError::from)?;
        forces[first.link] += kinematics
            .force_on_link(first.link, &(state.direction * state.tension), &anchor)
            .map_err(PathError::from)?;
        Ok(forces)
    }
}

impl EnergyTerm for TendonTerm {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let state = self.state(x)?;
        let (tension, slope) = self.law.tension(state.length);
        let energy = self.law.energy(state.length);
        if tension == 0.0 && slope == 0.0 {
            return Ok(energy);
        }
        let pull = state.direction * tension;
        for &(node, share) in &self.nodes {
            gradient[node] += pull * share;
        }
        if let Some(matrix) = stiffness {
            let along = state.direction * state.direction.transpose();
            let across = if state.span > 0.0 {
                (Matrix3::identity() - along) * (tension / state.span)
            } else {
                Matrix3::zeros()
            };
            let block = along * slope + across;
            for &(row, row_share) in &self.nodes {
                for &(column, column_share) in &self.nodes {
                    matrix.add(row, column, &(block * (row_share * column_share)));
                }
            }
        }
        Ok(energy)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        // Every pair of the nodes lies in one group of two of their fours.
        let fours: Vec<[usize; 4]> = self
            .nodes
            .chunks(4)
            .map(|chunk| {
                let mut four = [chunk[0].0; 4];
                for (slot, (node, _)) in four.iter_mut().zip(chunk) {
                    *slot = *node;
                }
                four
            })
            .collect();
        let mut groups = Vec::new();
        for (index, first) in fours.iter().enumerate() {
            for second in &fours[index..] {
                let mut group = [0; 8];
                group[..4].copy_from_slice(first);
                group[4..].copy_from_slice(second);
                groups.push(group);
            }
        }
        groups
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn law() -> TendonLaw {
        TendonLaw {
            peak_force: 200.0,
            slack_length: 0.1,
            strain_at_peak_force: 0.04,
        }
    }

    #[test]
    fn the_law_is_the_line_models_tendon_curve_and_its_energy_its_integral() {
        let law = law();
        assert_eq!(law.tension(0.099), (0.0, 0.0));
        let (at_peak, _) = law.tension(0.104);
        assert!((at_peak - 200.0).abs() < 1e-6, "{at_peak}");
        let (length, step) = (0.1025, 1e-7);
        let slope = (law.energy(length + step) - law.energy(length - step)) / (2.0 * step);
        assert!((slope - law.tension(length).0).abs() < 1e-5 * law.tension(length).0);
        let rate = (law.tension(length + step).0 - law.tension(length - step).0) / (2.0 * step);
        assert!((rate - law.tension(length).1).abs() < 1e-5 * rate);
    }

    #[test]
    fn the_gradient_and_stiffness_are_the_energys_derivatives() -> Result<(), SolidError> {
        let term = TendonTerm {
            nodes: vec![(0, 0.25), (1, 0.75)],
            anchor: Vector3::new(0.0, -0.08, 0.01),
            beyond: 0.03,
            law: law(),
        };
        let x = vec![
            Vector3::new(0.001, 0.0, 0.0),
            Vector3::new(0.0, 0.002, 0.001),
        ];
        let mut gradient = vec![Vector3::zeros(); 2];
        let mut matrix = BlockMatrix::for_elements(2, &[[0usize, 1]]);
        let energy = term.accumulate(&x, &mut gradient, Some(&mut matrix), Curvature::Exact)?;
        assert!(energy > 0.0);
        let step = 1e-8;
        for node in 0..2 {
            for axis in 0..3 {
                let shifted = |by: f64| -> Result<(f64, Vec<Vector3<f64>>), SolidError> {
                    let mut moved = x.clone();
                    moved[node][axis] += by;
                    let mut g = vec![Vector3::zeros(); 2];
                    let e = term.accumulate(&moved, &mut g, None, Curvature::Exact)?;
                    Ok((e, g))
                };
                let ((up, g_up), (down, g_down)) = (shifted(step)?, shifted(-step)?);
                let slope = (up - down) / (2.0 * step);
                assert!(
                    (slope - gradient[node][axis]).abs() < 1e-6 * gradient[node].norm().max(1.0),
                    "gradient {node} {axis}: {slope} against {}",
                    gradient[node][axis]
                );
                for other in 0..2 {
                    let column = (g_up[other] - g_down[other]) / (2.0 * step);
                    let block = matrix
                        .blocks()
                        .find(|(r, c, _)| *r == other && *c == node)
                        .map(|(_, _, b)| *b)
                        .unwrap_or_else(Matrix3::zeros);
                    for row in 0..3 {
                        assert!(
                            (column[row] - block[(row, axis)]).abs() < 1e-4 * block.norm().max(1.0),
                            "stiffness ({other}, {node}) [{row}, {axis}]"
                        );
                    }
                }
            }
        }
        Ok(())
    }
}
