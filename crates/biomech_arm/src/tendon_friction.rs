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
//!
//! In motion ([`TendonFriction::in_motion`], given to
//! [`biomech::model::Model::with_sheath_friction`]) the direction of
//! sliding follows each unit's shortening speed, smoothed over
//! [`SLIDING_SPEED`]; off, the model's evaluation is bit for bit the
//! frictionless one.

use biomech::path::{MusclePath, Sliding};
use biomech::sheath_friction::SheathFriction;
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

/// The sliding speed, in metres per second, over which friction in motion
/// turns from resisting lengthening to resisting shortening
/// (`u / √(u² + ε²)`, R18g section 7.1, L2). **Chosen**: no source
/// measures how sheath friction behaves near zero speed (gliding resistance
/// does not depend on speed from 2 to 12 mm/s, `moriya2011`; R18g section
/// 3); 1 mm/s is a tenth of the slowest speed tested, so friction is at
/// least 99.5 per cent developed at 10 mm/s.
pub const SLIDING_SPEED: f64 = 0.001;

impl TendonFriction {
    /// The friction of every muscle of `arm` for the model's evaluation in
    /// motion: `None` when off.
    pub fn in_motion(&self, arm: &Arm) -> Result<Option<SheathFriction>, ArmError> {
        if !self.enabled {
            return Ok(None);
        }
        let coefficients = arm
            .model
            .muscles()
            .iter()
            .map(|muscle| self.coefficients(arm, &muscle.name))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(SheathFriction {
            coefficients,
            sliding_speed: SLIDING_SPEED,
        }))
    }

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
