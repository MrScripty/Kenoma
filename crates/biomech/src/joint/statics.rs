//! The pose in which all forces on the skeleton balance.
//!
//! Some joint coordinates are given (for example the angle an elbow is
//! flexed to); the others are free and settle where gravity, the force
//! elements and any applied loads leave no net force along them. The
//! coordinates are found by Newton's method on the out-of-balance forces
//! with an added stiffness: each step solves `(K + μ I) Δq = f` with `K` the
//! stiffness of the system (minus the derivative of the forces) and `μ` a
//! stiffness that is raised until the step is short and releases energy
//! (the forces do positive work along it) and lowered again after every
//! successful step. With `μ` large the step simply follows the forces, which
//! is what moves a joint whose ligaments are still slack; with `μ` small it
//! is Newton's step. Descending in energy leads to a stable balance, and it
//! copes with contact and ligaments switching on and off, where the forces
//! are not smooth functions of the pose.
//!
//! Lengths and angles are put on one footing by measuring each coordinate in
//! units of a characteristic step (`step`); the out-of-balance force of a
//! coordinate times that step is then an energy, and the tolerance is given
//! in joules.

use std::sync::Arc;

use nalgebra::{DMatrix, DVector, Vector6};

use super::{element_forces, element_forces_linearised, ElementError, ForceElement, SkeletonState};
use crate::multibody::{Multibody, MultibodyError};

#[derive(Debug, thiserror::Error)]
pub enum StaticsError {
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
    #[error(transparent)]
    Element(#[from] ElementError),
    #[error("the applied loads could not be evaluated: {0}")]
    Applied(String),
    #[error("coordinate {coordinate} is listed as free but the skeleton has {count} coordinates")]
    UnknownCoordinate { coordinate: usize, count: usize },
    #[error("expected {expected} values but received {found}")]
    WrongLength { expected: usize, found: usize },
    #[error(
        "no balance found after {iterations} iterations: the largest out-of-balance force times \
         its coordinate's step is still {imbalance} J"
    )]
    NotConverged { iterations: usize, imbalance: f64 },
}

/// Settings of [`StaticProblem::solve`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticSettings {
    /// Largest out-of-balance force times characteristic step accepted, in joules.
    pub tolerance: f64,
    pub max_iterations: usize,
}

impl Default for StaticSettings {
    fn default() -> Self {
        // With a step of 1 mm this is a force of one micronewton.
        Self {
            tolerance: 1e-9,
            max_iterations: 400,
        }
    }
}

/// Joint forces applied in addition to gravity and the force elements, as a
/// function of the pose (muscle tensions act through pose-dependent moment
/// arms; a load on a body acts through that body's Jacobian).
pub type AppliedForces<'a> = dyn Fn(&DVector<f64>) -> Result<DVector<f64>, StaticsError> + 'a;

/// A balance problem: which coordinates are free and what acts on the skeleton.
pub struct StaticProblem<'a> {
    pub skeleton: &'a Multibody,
    pub elements: &'a [Arc<dyn ForceElement>],
    /// Indices of the coordinates that are solved for. The others keep the
    /// values they have in the starting pose.
    pub free: &'a [usize],
    /// Characteristic step of each free coordinate (metres or radians), in
    /// the order of `free`.
    pub step: &'a [f64],
    pub applied: &'a AppliedForces<'a>,
}

/// Where the search for balance stands: the starting pose, or the pose after
/// one accepted step. Shown to the observer of
/// [`StaticProblem::solve_observed`].
#[derive(Clone, Debug)]
pub struct StaticIterate {
    /// Number of accepted steps so far; zero for the starting pose.
    pub iteration: usize,
    pub q: DVector<f64>,
    /// Largest out-of-balance force times its coordinate's characteristic
    /// step, in joules.
    pub imbalance: f64,
    /// The stiffness added to the system for the step that led here, in
    /// joules per characteristic step squared; for the starting pose, the
    /// value the first step tries first.
    pub added_stiffness: f64,
    /// Number of times the added stiffness was raised before the step was
    /// accepted; zero for the starting pose.
    pub rejected_trials: usize,
}

/// A pose in balance.
#[derive(Clone, Debug)]
pub struct StaticSolution {
    pub q: DVector<f64>,
    /// Net joint force on every coordinate. Zero (to tolerance) on the free
    /// coordinates; on a given coordinate it is the force that the rest of
    /// the system exerts along it, so holding it there takes the opposite.
    pub net_force: DVector<f64>,
    pub iterations: usize,
}

impl StaticProblem<'_> {
    /// Longest step taken at once, in characteristic steps.
    const LONGEST_STEP: f64 = 2.0;

    /// Net joint force on every coordinate at rest in pose `q`: gravity,
    /// force elements and applied loads together.
    pub fn net_force(&self, q: &DVector<f64>) -> Result<DVector<f64>, StaticsError> {
        self.net_force_with(q, false)
    }

    /// [`StaticProblem::net_force`]; with `linearised`, each element answers
    /// to first order in the change of pose since it was last applied
    /// ([`ForceElement::apply_linearised`]), as the finite differences of the
    /// stiffness need.
    fn net_force_with(
        &self,
        q: &DVector<f64>,
        linearised: bool,
    ) -> Result<DVector<f64>, StaticsError> {
        let n = self.skeleton.coordinate_count();
        let kinematics = self.skeleton.kinematics(q)?;
        let external: Vec<Vector6<f64>> = if self.elements.is_empty() {
            Vec::new()
        } else {
            let state = SkeletonState {
                skeleton: self.skeleton,
                q,
                kinematics: &kinematics,
                motion: None,
            };
            if linearised {
                element_forces_linearised(self.elements, &state)?.0
            } else {
                element_forces(self.elements, &state)?.0
            }
        };
        let zero = DVector::zeros(n);
        // Inverse dynamics at rest returns the joint forces that hold the
        // pose against gravity and the elements; the net force is its negative.
        let holding = self.skeleton.inverse_dynamics(q, &zero, &zero, &external)?;
        let applied = (self.applied)(q)?;
        if applied.len() != n {
            return Err(StaticsError::WrongLength {
                expected: n,
                found: applied.len(),
            });
        }
        Ok(applied - holding)
    }

    /// Finds the balance pose, starting from `start`.
    pub fn solve(
        &self,
        start: &DVector<f64>,
        settings: StaticSettings,
    ) -> Result<StaticSolution, StaticsError> {
        self.solve_observed(start, settings, &mut |_| {})
    }

    /// Finds the balance pose exactly as [`StaticProblem::solve`] does, and
    /// shows `observer` the starting pose and the pose after every accepted
    /// step, so that the path to balance can be drawn or recorded.
    pub fn solve_observed(
        &self,
        start: &DVector<f64>,
        settings: StaticSettings,
        observer: &mut dyn FnMut(&StaticIterate),
    ) -> Result<StaticSolution, StaticsError> {
        let n = self.skeleton.coordinate_count();
        if self.step.len() != self.free.len() {
            return Err(StaticsError::WrongLength {
                expected: self.free.len(),
                found: self.step.len(),
            });
        }
        if let Some(&coordinate) = self.free.iter().find(|&&index| index >= n) {
            return Err(StaticsError::UnknownCoordinate {
                coordinate,
                count: n,
            });
        }
        let m = self.free.len();
        // Out-of-balance force of each free coordinate times its step.
        let imbalance_with = |q: &DVector<f64>,
                              linearised: bool|
         -> Result<(DVector<f64>, DVector<f64>), StaticsError> {
            let net = self.net_force_with(q, linearised)?;
            let scaled =
                DVector::from_iterator(m, (0..m).map(|i| net[self.free[i]] * self.step[i]));
            Ok((scaled, net))
        };
        let imbalance = |q: &DVector<f64>| imbalance_with(q, false);
        let moved = |q: &DVector<f64>, change: &DVector<f64>| {
            let mut out = q.clone();
            for i in 0..m {
                out[self.free[i]] += change[i] * self.step[i];
            }
            out
        };

        let mut q = start.clone();
        let (mut residual, mut net) = imbalance(&q)?;
        // Added stiffness, in joules per characteristic step squared. It
        // starts large enough that the first step is at most one such step.
        let mut added = residual.amax().max(settings.tolerance);
        observer(&StaticIterate {
            iteration: 0,
            q: q.clone(),
            imbalance: residual.amax(),
            added_stiffness: added,
            rejected_trials: 0,
        });
        for iteration in 0..settings.max_iterations {
            if residual.amax() <= settings.tolerance || m == 0 {
                return Ok(StaticSolution {
                    q,
                    net_force: net,
                    iterations: iteration,
                });
            }
            // Stiffness: minus the change of the imbalance per unit of each
            // scaled coordinate, by central differences. Conservative forces
            // make it symmetric; the average of the two halves is used. The
            // elements were last applied at `q`, and answer the differences
            // to first order about it (`apply_linearised`).
            const DIFFERENCE: f64 = 1e-4;
            let mut stiffness = DMatrix::zeros(m, m);
            for column in 0..m {
                let mut change = DVector::zeros(m);
                change[column] = DIFFERENCE;
                let forward = imbalance_with(&moved(&q, &change), true)?.0;
                change[column] = -DIFFERENCE;
                let backward = imbalance_with(&moved(&q, &change), true)?.0;
                stiffness.set_column(column, &((backward - forward) / (2.0 * DIFFERENCE)));
            }
            let stiffness = (&stiffness + stiffness.transpose()) * 0.5;
            let mut accepted = false;
            for rejected_trials in 0..80 {
                let system = &stiffness + DMatrix::identity(m, m) * added;
                // A system that is not positive definite, or a step longer
                // than the trust length, needs more added stiffness.
                let change = system
                    .cholesky()
                    .map(|factor| factor.solve(&residual))
                    .filter(|change| change.amax() <= Self::LONGEST_STEP);
                let Some(change) = change else {
                    added *= 4.0;
                    continue;
                };
                let trial = moved(&q, &change);
                if let Ok((trial_residual, trial_net)) = imbalance(&trial) {
                    // Work done by the forces along the step (trapezoid
                    // rule): the energy the step released.
                    let released = 0.5 * (&residual + &trial_residual).dot(&change);
                    if released >= 1e-4 * residual.dot(&change)
                        || trial_residual.amax() <= settings.tolerance
                    {
                        q = trial;
                        residual = trial_residual;
                        net = trial_net;
                        observer(&StaticIterate {
                            iteration: iteration + 1,
                            q: q.clone(),
                            imbalance: residual.amax(),
                            added_stiffness: added,
                            rejected_trials,
                        });
                        added *= 0.25;
                        accepted = true;
                        break;
                    }
                }
                added *= 4.0;
            }
            if !accepted {
                return Err(StaticsError::NotConverged {
                    iterations: iteration + 1,
                    imbalance: residual.amax(),
                });
            }
        }
        if residual.amax() <= settings.tolerance {
            return Ok(StaticSolution {
                q,
                net_force: net,
                iterations: settings.max_iterations,
            });
        }
        Err(StaticsError::NotConverged {
            iterations: settings.max_iterations,
            imbalance: residual.amax(),
        })
    }
}
