//! The skeleton and the tissue that moves it, advanced through time together.
//!
//! The skeleton has inertia; by default the tissue has none of its own and
//! is always in balance with the pose and with the rate at which its fibres
//! change length ([`super::coupled`]). Given inertia ([`super::dynamics`]),
//! the tissue's step is its integrator's, solved once at the pose this
//! scheme puts the skeleton in, and the inertial forces of the tissue the
//! bones carry come back in its joint forces: the coupling stays staggered,
//! one tissue solve a step. Each needs the other: the skeleton's acceleration
//! depends on the tissue's joint forces, and those depend on where the
//! skeleton is and how fast it got there.
//!
//! # The scheme
//!
//! One step of length `Δt` from time `n` to `n + 1` is the velocity form of
//! the Störmer–Verlet (leapfrog) method, with one solve of the tissue:
//!
//! ```text
//! q₁ = q₀ + Δt v₀ + ½ Δt² a₀            the pose at the end of the step
//! τ₁ = tissue stepped to q₁ over Δt      its joint forces there
//! a₁ = acceleration at (q₁, v, τ₁)       with v first predicted as v₀ + Δt a₀
//! v₁ = v₀ + ½ Δt (a₀ + a₁)               then a₁ evaluated again at v₁
//! ```
//!
//! The pose is fixed before the tissue is solved, so the tissue is solved
//! once per step, which matters because that solve is nearly all of the
//! cost. Eliminating the speeds gives `q₂ − 2 q₁ + q₀ = Δt² a₁`, the central
//! difference for the acceleration: for forces that depend on the pose alone
//! the method is of second order and unchanged by reversing time, so its
//! energy error stays bounded instead of growing. The tissue's forces also
//! depend on speed, through the fibres' force–velocity factor, and that
//! speed is the mean over the step just taken (`(q₁ − q₀)/Δt`): the scheme
//! treats the tissue's damping explicitly, half a step late.
//!
//! # How large a step is stable
//!
//! Two things limit the step. Both follow from putting a linear joint
//! force into the recurrence above, for one coordinate of inertia `I`.
//!
//! - **Stiffness.** With `τ = −k q` the recurrence is
//!   `q₂ − (2 − Δt² k/I) q₁ + q₀ = 0`, whose solutions stay bounded when
//!   `|2 − Δt² k/I| ≤ 2`: `Δt ≤ 2 √(I/k)`. Here `k` is the tissue's joint
//!   stiffness with the fibres' length changes resisted as they are within
//!   one step, in effect that of its tendons.
//! - **Damping.** With `τ₁ = −c (q₁ − q₀)/Δt`, the form the tissue's
//!   force–velocity factor takes, the change of pose per step obeys
//!   `d₂ = (1 − c Δt/I) d₁`, bounded when `Δt ≤ 2 I/c`. Here `c` is the
//!   tissue's joint damping, `r² σ₀ A a f_act f_v' / (v_max l₀)` for a
//!   muscle of moment arm `r`, cross-section `A` and fibre length `l₀`.
//!
//! Measured on the block of muscle across a hinge in
//! `tests/tissue_skeleton.rs` (fully active, damping limit `2 I/c` = 1.0 s,
//! no tendon): every step from 2 ms to 128 ms stayed stable. What grew with
//! the step was the error and the cost. The share of the work exchanged
//! that the account below fails to find was 4e-6 at 2 ms, 7e-5 at 8 ms,
//! 1e-3 at 32 ms and 2e-2 at 128 ms, fourfold for each doubling as a
//! second-order method should give; and the tissue's search needed 2
//! iterations a step at 2 ms, 4 at 16 ms and 35 at 128 ms, because the
//! further a step goes from the last balance the longer the search runs
//! with a tangent that is not positive definite. On that problem the step
//! is therefore set by accuracy and by the cost of the tissue's search,
//! not by stability.
//!
//! An implicit coupling (solving for the pose and the tissue together)
//! would have no such limit, but each of its iterations is a tissue solve,
//! and the step is in any case held to a few milliseconds by accuracy:
//! activation changes on a time scale of 15 ms, and the fibre rate is a
//! first-order backward difference.
//!
//! # Work
//!
//! The work the tissue does on the skeleton over a step is taken as
//! `½ (τ₀ + τ₁) · (q₁ − q₀)`, and the energy lost in joint damping as the
//! mean of the damping power at the two ends times `Δt`. With these the
//! change in the skeleton's mechanical energy is accounted for to second
//! order in the step.

use nalgebra::DVector;

use super::coupled::{CoupledError, CoupledTissue, TissueLoad};
use crate::multibody::Multibody;

/// The skeleton's state and the tissue's load on it at one instant.
#[derive(Clone, Debug)]
pub struct Motion {
    /// Seconds since the motion began.
    pub time: f64,
    /// Joint coordinates.
    pub q: DVector<f64>,
    /// Joint speeds.
    pub qd: DVector<f64>,
    /// Joint accelerations in this state under `load`.
    pub qdd: DVector<f64>,
    /// What the tissue does to the skeleton in this state.
    pub load: TissueLoad,
}

/// Energy exchanged during one step, in joules.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepWork {
    /// Work done by the tissue on the skeleton.
    pub tissue: f64,
    /// Energy removed by joint damping.
    pub damping: f64,
}

/// The joint forces of actuators beside the tissue in pose `q` with speeds
/// `qd` ([`Drive::step_applying`]).
pub type Applied<'a, E> = dyn FnMut(&DVector<f64>, &DVector<f64>) -> Result<DVector<f64>, E> + 'a;

/// A skeleton moved by tissue alone, with optional viscous joint damping.
pub struct Drive<'a> {
    pub skeleton: &'a Multibody,
    /// Viscous damping of each joint coordinate, in N·m·s/rad (or N·s/m).
    pub damping: &'a DVector<f64>,
    /// Masses of `skeleton` whose weight the tissue carries instead
    /// ([`super::dynamics`]), on a skeleton of the same links that has no
    /// other mass: their weight is taken off the skeleton, their inertia
    /// stays on it. For a quasi-static tissue that has been given its weight:
    /// its inertia rides with the bones, its weight acts through the tissue,
    /// and nothing is counted twice. `None` takes nothing off.
    pub relieved: Option<&'a Multibody>,
}

impl Drive<'_> {
    fn acceleration(
        &self,
        q: &DVector<f64>,
        qd: &DVector<f64>,
        load: &TissueLoad,
    ) -> Result<DVector<f64>, CoupledError> {
        self.acceleration_with(q, qd, load, None)
    }

    /// The acceleration under `load`, with the joint forces `extra` of
    /// another actuator added when given.
    fn acceleration_with(
        &self,
        q: &DVector<f64>,
        qd: &DVector<f64>,
        load: &TissueLoad,
        extra: Option<&DVector<f64>>,
    ) -> Result<DVector<f64>, CoupledError> {
        let mut applied = &load.joint_forces - self.damping.component_mul(qd);
        if let Some(extra) = extra {
            applied += extra;
        }
        if let Some(relieved) = self.relieved {
            // The joint force that holds the relieved masses still against
            // gravity is their weight's: supplying it takes the weight off.
            let zero = DVector::zeros(q.len());
            applied += relieved.inverse_dynamics(q, &zero, &zero, &[])?;
        }
        Ok(self.skeleton.forward_dynamics(q, qd, &applied, &[])?)
    }

    /// Starts a motion in pose `q` with speeds `qd`: the tissue is brought
    /// to balance there with its fibres held still.
    pub fn begin(
        &self,
        tissue: &mut CoupledTissue,
        q: DVector<f64>,
        qd: DVector<f64>,
        activations: &[Vec<f64>],
    ) -> Result<Motion, CoupledError> {
        let load = tissue.hold(self.skeleton, &q, activations)?;
        let qdd = self.acceleration(&q, &qd, &load)?;
        Ok(Motion {
            time: 0.0,
            q,
            qd,
            qdd,
            load,
        })
    }

    /// Starts a motion in pose `q` with speeds `qd` from a load the tissue
    /// has already been found to apply there (the result of its last step
    /// or hold in that pose).
    pub fn resume(
        &self,
        q: DVector<f64>,
        qd: DVector<f64>,
        load: TissueLoad,
    ) -> Result<Motion, CoupledError> {
        let qdd = self.acceleration(&q, &qd, &load)?;
        Ok(Motion {
            time: 0.0,
            q,
            qd,
            qdd,
            load,
        })
    }

    /// Advances `motion` and the tissue by `time_step` seconds;
    /// `activations` are those at the end of the step. See the module
    /// description for the scheme. On an error the motion is unchanged and
    /// the tissue is left in the shape it had.
    pub fn step(
        &self,
        tissue: &mut CoupledTissue,
        motion: &mut Motion,
        activations: &[Vec<f64>],
        time_step: f64,
    ) -> Result<StepWork, CoupledError> {
        let dt = time_step;
        let q = &motion.q + &motion.qd * dt + &motion.qdd * (0.5 * dt * dt);
        let load = tissue.step(self.skeleton, &q, activations, dt)?;
        let predicted = &motion.qd + &motion.qdd * dt;
        let first = self.acceleration(&q, &predicted, &load)?;
        let qd = &motion.qd + (&motion.qdd + first) * (0.5 * dt);
        let qdd = self.acceleration(&q, &qd, &load)?;
        let moved = &q - &motion.q;
        let work = StepWork {
            tissue: 0.5 * (&motion.load.joint_forces + &load.joint_forces).dot(&moved),
            damping: 0.5
                * dt
                * (self.damping.component_mul(&motion.qd).dot(&motion.qd)
                    + self.damping.component_mul(&qd).dot(&qd)),
        };
        *motion = Motion {
            time: motion.time + dt,
            q,
            qd,
            qdd,
            load,
        };
        Ok(work)
    }

    /// [`Self::resume`] with the joint forces `applied(q, qd)` of other
    /// actuators acting beside the tissue (line muscles, which pull on the
    /// bones with no body of their own).
    pub fn resume_applying<E: From<CoupledError>>(
        &self,
        q: DVector<f64>,
        qd: DVector<f64>,
        load: TissueLoad,
        applied: &mut Applied<'_, E>,
    ) -> Result<Motion, E> {
        let extra = applied(&q, &qd)?;
        let qdd = self.acceleration_with(&q, &qd, &load, Some(&extra))?;
        Ok(Motion {
            time: 0.0,
            q,
            qd,
            qdd,
            load,
        })
    }

    /// [`Self::step`] with the joint forces `applied(q, qd)` of other
    /// actuators acting beside the tissue, evaluated wherever the scheme
    /// evaluates the acceleration: at the end of the step with the predicted
    /// speed, then with the speed found. Their work is not in the returned
    /// account; it is `½ (τ₀ + τ₁) · (q₁ − q₀)` with their joint forces at
    /// the two ends, as the tissue's.
    pub fn step_applying<E: From<CoupledError>>(
        &self,
        tissue: &mut CoupledTissue,
        motion: &mut Motion,
        activations: &[Vec<f64>],
        time_step: f64,
        applied: &mut Applied<'_, E>,
    ) -> Result<StepWork, E> {
        let dt = time_step;
        let q = &motion.q + &motion.qd * dt + &motion.qdd * (0.5 * dt * dt);
        let load = tissue.step(self.skeleton, &q, activations, dt)?;
        let predicted = &motion.qd + &motion.qdd * dt;
        let extra = applied(&q, &predicted)?;
        let first = self.acceleration_with(&q, &predicted, &load, Some(&extra))?;
        let qd = &motion.qd + (&motion.qdd + first) * (0.5 * dt);
        let extra = applied(&q, &qd)?;
        let qdd = self.acceleration_with(&q, &qd, &load, Some(&extra))?;
        let moved = &q - &motion.q;
        let work = StepWork {
            tissue: 0.5 * (&motion.load.joint_forces + &load.joint_forces).dot(&moved),
            damping: 0.5
                * dt
                * (self.damping.component_mul(&motion.qd).dot(&motion.qd)
                    + self.damping.component_mul(&qd).dot(&qd)),
        };
        *motion = Motion {
            time: motion.time + dt,
            q,
            qd,
            qdd,
            load,
        };
        Ok(work)
    }
}
