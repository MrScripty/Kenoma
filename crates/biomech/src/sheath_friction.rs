//! Friction where tendons slide in their sheaths, in the model's motion
//! (R18g; an option of [`crate::model::Model`], off unless given).
//!
//! Past each wrap with a friction coefficient μ the tension towards the
//! insertion is `exp(−μ θ s)` of the tension before it (the capstan
//! relation; [`MusclePath::unit_tension_forces_sliding`]), θ the angle the
//! path turns through there and `s` the direction of sliding. In motion `s`
//! follows the unit's shortening speed `u`, smoothed through zero as
//! `u / √(u² + ε²)` (R18g section 7.1, L2), so that a tendon held still
//! feels no friction and the joint forces stay continuous in the speeds.
//! ε is [`SheathFriction::sliding_speed`].
//!
//! The tension the muscle produces is the tension at its own end; the joint
//! forces beyond a sheath are reduced while it shortens and raised while it
//! lengthens. The difference between the power the tendon takes from the
//! fibres and the power the joints receive is turned into heat
//! ([`SheathFriction::dissipation`]).

use nalgebra::DVector;

use crate::multibody::{Kinematics, Multibody, MultibodyError};
use crate::path::{MusclePath, PathError, Sliding};

/// The friction coefficients of every muscle's sheathed wraps, and the
/// sliding speed below which friction fades.
#[derive(Clone, Debug, PartialEq)]
pub struct SheathFriction {
    /// One list per muscle, in the model's order: the coefficient of each
    /// of its path's wraps, in the path's order (zero where it has none).
    pub coefficients: Vec<Vec<f64>>,
    /// The speed ε, in metres per second, over which the direction of
    /// sliding turns from −1 to +1 (`u / √(u² + ε²)`).
    pub sliding_speed: f64,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SheathFrictionError {
    #[error("friction is given for {found} muscles but the model has {expected}")]
    WrongLength { expected: usize, found: usize },
    #[error("the sliding speed must be positive and finite, not {0}")]
    SlidingSpeed(f64),
    #[error("muscle {muscle}: a friction coefficient must be finite and not negative")]
    Coefficient { muscle: usize },
}

impl SheathFriction {
    /// Checks the friction against a model of `muscles` muscles.
    pub fn validated(self, muscles: usize) -> Result<Self, SheathFrictionError> {
        if self.coefficients.len() != muscles {
            return Err(SheathFrictionError::WrongLength {
                expected: muscles,
                found: self.coefficients.len(),
            });
        }
        if !(self.sliding_speed.is_finite() && self.sliding_speed > 0.0) {
            return Err(SheathFrictionError::SlidingSpeed(self.sliding_speed));
        }
        for (muscle, list) in self.coefficients.iter().enumerate() {
            if list.iter().any(|mu| !(mu.is_finite() && *mu >= 0.0)) {
                return Err(SheathFrictionError::Coefficient { muscle });
            }
        }
        Ok(self)
    }

    /// Whether muscle `index` has any sheathed wrap.
    pub fn acts_on(&self, index: usize) -> bool {
        self.coefficients
            .get(index)
            .is_some_and(|list| list.iter().any(|mu| *mu != 0.0))
    }

    /// The direction of sliding for a unit lengthening at `velocity`
    /// (m/s): +1 shortening, −1 lengthening, smoothed through zero.
    pub fn direction(&self, velocity: f64) -> f64 {
        let shortening = -velocity;
        shortening / shortening.hypot(self.sliding_speed)
    }

    /// The joint forces of unit tension at the muscle's end of muscle
    /// `index`'s path while the unit lengthens at `velocity`; `None` when
    /// the muscle has no sheathed wrap (its joint forces are its moment
    /// arms).
    pub fn joint_forces(
        &self,
        index: usize,
        path: &MusclePath,
        skeleton: &Multibody,
        q: &DVector<f64>,
        kinematics: &Kinematics,
        velocity: f64,
    ) -> Result<Option<DVector<f64>>, SheathFrictionFailure> {
        if !self.acts_on(index) {
            return Ok(None);
        }
        let sliding = Sliding {
            friction: &self.coefficients[index],
            direction: self.direction(velocity),
        };
        let unit = path.unit_tension_forces_sliding(skeleton, kinematics, Some(sliding))?;
        Ok(Some(skeleton.generalized_force(q, &unit.forces)?))
    }

    /// Power turned into heat in the sheaths, in watts: the tension times
    /// the difference between the rate the path shortens and the power per
    /// unit tension the joints receive.
    pub fn dissipation(
        tension: f64,
        moment_arms: &DVector<f64>,
        joint_forces: &DVector<f64>,
        qd: &DVector<f64>,
    ) -> f64 {
        tension * (moment_arms - joint_forces).dot(qd)
    }
}

/// What can go wrong finding a muscle's joint forces with friction.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SheathFrictionFailure {
    #[error(transparent)]
    Path(#[from] PathError),
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_direction_of_sliding_is_smooth_and_odd() {
        let friction = SheathFriction {
            coefficients: vec![vec![0.03]],
            sliding_speed: 1e-3,
        };
        assert_eq!(friction.direction(0.0), 0.0);
        assert!((friction.direction(-1.0) - 1.0).abs() < 1e-6);
        assert!((friction.direction(1.0) + 1.0).abs() < 1e-6);
        assert!((friction.direction(-1e-3) - 0.5_f64.sqrt()).abs() < 1e-12);
        assert_eq!(friction.direction(0.2), -friction.direction(-0.2));
    }

    #[test]
    fn bad_friction_is_refused() {
        let good = SheathFriction {
            coefficients: vec![vec![0.03], vec![]],
            sliding_speed: 1e-3,
        };
        assert!(good.clone().validated(2).is_ok());
        assert!(good.clone().validated(3).is_err());
        let slow = SheathFriction {
            sliding_speed: 0.0,
            ..good.clone()
        };
        assert!(slow.validated(2).is_err());
        let negative = SheathFriction {
            coefficients: vec![vec![-0.1], vec![]],
            ..good
        };
        assert!(negative.validated(2).is_err());
    }
}
