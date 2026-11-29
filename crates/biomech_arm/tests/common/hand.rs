//! How the tests hold a weight in the hand: by default in the lumped grasp,
//! by the finger flexors and the handle's friction (grasp round 2), with a
//! squeeze that follows the load (R19b's grip law, grasp round 3), or, with
//! `KENOMA_HAND=welded`, fixed to the hand at the `grip` landmark as before.
//! `KENOMA_GRIP=constant` holds the squeeze constant at the motion's largest
//! need, with no safety margin, as grasp round 2 did.

use std::error::Error;

use biomech::task::Target;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::grasp::{GripLaw, GripPlan};
use biomech_arm::{Arm, ArmError};
use nalgebra::DVector;

/// How a held weight is carried ([`biomech_arm::grasp::Hold`]).
pub use biomech_arm::grasp::Hold as Hand;

/// `KENOMA_HAND`: `welded`, or `grasp` (the default when unset).
pub fn hand() -> Hand {
    match std::env::var("KENOMA_HAND").as_deref() {
        Ok("welded") => Hand::Welded,
        _ => Hand::Grasp,
    }
}

/// `KENOMA_GRIP`: `constant` for grasp round 2's constant squeeze, or the
/// grip law (the default when unset).
pub fn constant_grip() -> bool {
    matches!(std::env::var("KENOMA_GRIP").as_deref(), Ok("constant"))
}

/// `definition` holding `mass` kilograms in the hand as [`hand`] says, for
/// a movement of `duration` seconds that `motion` gives, planned at
/// `times`. In the grasp, the squeeze follows the load by R19b's grip law
/// ([`ArmDefinition::grasping_with`]), and the plan is returned for
/// [`steer`]; with `KENOMA_GRIP=constant` it is the largest friction needs
/// through the motion ([`ArmDefinition::grasping_through`]) and there is no
/// plan; welded, the motion is not needed.
pub fn holding_weight(
    definition: ArmDefinition,
    mass: f64,
    motion: impl Fn(&Arm, f64) -> Result<DVector<f64>, ArmError>,
    times: &[f64],
    duration: f64,
) -> Result<(ArmDefinition, Option<GripPlan>), Box<dyn Error>> {
    Ok(match hand() {
        Hand::Welded => (definition.carrying("grip", mass)?, None),
        Hand::Grasp if constant_grip() => (definition.grasping_through(mass, motion, times)?, None),
        Hand::Grasp => {
            let law = GripLaw::default().for_movement(duration);
            let (definition, plan) = definition.grasping_with(mass, motion, times, &law)?;
            (definition, Some(plan))
        }
    })
}

/// The grip plan, if any, ready to steer the grasp's target of one arm.
pub struct Steer<'a> {
    plan: Option<(&'a GripPlan, usize)>,
}

impl<'a> Steer<'a> {
    pub fn new(grip: &'a Option<GripPlan>, arm: &Arm) -> Result<Self, ArmError> {
        let plan = match grip {
            Some(plan) => Some((
                plan,
                arm.coordinate(biomech_arm::grasp::GRASP)
                    .ok_or_else(|| ArmError::Grasp("no grasp coordinate".into()))?,
            )),
            None => None,
        };
        Ok(Self { plan })
    }

    /// `target` with the grasp's angle, speed and acceleration the plan
    /// gives at `time` (unchanged without a plan).
    pub fn apply(&self, mut target: Target, time: f64) -> Target {
        if let Some((plan, index)) = self.plan {
            let (q, qd, qdd) = plan.angle(time, None);
            target.q[index] = q;
            target.qd[index] = qd;
            target.qdd[index] = qdd;
        }
        target
    }
}

/// The arm's reference pose (the grasp, when there is one, closed on the
/// handle) with the named coordinates set to `degrees`, in radians.
pub fn reference_with(arm: &Arm, degrees: &[(&str, f64)]) -> Result<DVector<f64>, ArmError> {
    let mut q = arm.reference_pose();
    for (name, value) in degrees {
        let index = arm
            .coordinate(name)
            .ok_or_else(|| ArmError::Grasp(format!("no coordinate {name}")))?;
        q[index] = value.to_radians();
    }
    Ok(q)
}

/// Times every 10 ms from 0 to `end` seconds, for planning the squeeze.
pub fn every_10_ms(end: f64) -> Vec<f64> {
    let steps = (end / 0.01).round() as usize;
    (0..=steps).map(|step| step as f64 * 0.01).collect()
}
