//! Friction where tendons slide in their sheaths (R18g; an option, off by
//! default).
//!
//! The line model's surfaces are frictionless pulleys. With this option a
//! surface marked with a sheath's friction coefficient (`friction` on a
//! wrapping cylinder of the definition: 0.03 for a synovial sheath or
//! pulley, 0.1 for paratenon on bone, `[sheath_friction]` of `spec.toml`)
//! passes on only `exp(−μ θ)` of the tension towards the insertion while
//! the muscle shortens and `exp(+μ θ)` while it lengthens, θ the angle the
//! path turns through there (the capstan relation). The joint forces a
//! muscle produces then depend on which way its tendon slides: a muscle is
//! weaker shortening than lengthening by `exp(2 μ θ)` at the joints beyond
//! its sheaths.
//!
//! Off, the forces are exactly the frictionless ones
//! ([`MusclePath::unit_tension_forces`]).

use biomech::path::{MusclePath, Sliding};
use nalgebra::DVector;

use crate::definition::Surface;
use crate::{Arm, ArmError};

/// Whether tendon friction is on, and how its coefficients are scaled
/// (1 for the values of the definition; a measurement may vary it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TendonFriction {
    pub enabled: bool,
    pub scale: f64,
}

impl Default for TendonFriction {
    /// Off.
    fn default() -> Self {
        Self {
            enabled: false,
            scale: 1.0,
        }
    }
}

impl TendonFriction {
    /// On, at the coefficients of the definition.
    pub fn on() -> Self {
        Self {
            enabled: true,
            scale: 1.0,
        }
    }

    /// The friction coefficient of each of a muscle's wraps, in the order
    /// of its path's wraps (zero when off).
    pub fn coefficients(&self, arm: &Arm, muscle: &str) -> Result<Vec<f64>, ArmError> {
        let definition = arm
            .definition
            .muscles
            .iter()
            .find(|m| m.name == muscle)
            .ok_or_else(|| ArmError::UnknownMuscle(muscle.into()))?;
        Ok(definition
            .wraps
            .iter()
            .map(|wrap| match wrap.surface {
                Surface::Cylinder { friction, .. } if self.enabled => friction * self.scale,
                _ => 0.0,
            })
            .collect())
    }

    /// The joint forces of unit tension in a muscle at the muscle's end, in
    /// pose `q`, while its tendon slides in `direction` (+1 shortening, −1
    /// lengthening): the moment arms, reduced or raised past each sheath.
    pub fn moment_arms(
        &self,
        arm: &Arm,
        muscle: &str,
        q: &DVector<f64>,
        direction: f64,
    ) -> Result<DVector<f64>, ArmError> {
        let index = arm
            .muscle(muscle)
            .ok_or_else(|| ArmError::UnknownMuscle(muscle.into()))?;
        let path: &MusclePath = &arm.model.muscles()[index].path;
        let skeleton = arm.model.skeleton();
        let kinematics = skeleton.kinematics(q)?;
        let friction = self.coefficients(arm, muscle)?;
        let sliding = self.enabled.then_some(Sliding {
            friction: &friction,
            direction,
        });
        let path_error = |source| ArmError::Path {
            muscle: muscle.into(),
            source,
        };
        let unit = path
            .unit_tension_forces_sliding(skeleton, &kinematics, sliding)
            .map_err(path_error)?;
        Ok(skeleton.generalized_force(q, &unit.forces)?)
    }
}
