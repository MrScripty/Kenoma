//! How the tests hold a weight in the hand: by default in the lumped grasp,
//! by the finger flexors and the handle's friction (grasp round 2), or, with
//! `KENOMA_HAND=welded`, fixed to the hand at the `grip` landmark as before.

use std::error::Error;

use biomech_arm::definition::ArmDefinition;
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

/// `definition` holding `mass` kilograms in the hand as [`hand`] says. In
/// the grasp, the squeeze is the largest friction needs through the motion
/// `motion` gives at `times` ([`ArmDefinition::grasping_through`]); welded,
/// the motion is not needed.
pub fn holding_weight(
    definition: ArmDefinition,
    mass: f64,
    motion: impl Fn(&Arm, f64) -> Result<DVector<f64>, ArmError>,
    times: &[f64],
) -> Result<ArmDefinition, Box<dyn Error>> {
    Ok(match hand() {
        Hand::Welded => definition.carrying("grip", mass)?,
        Hand::Grasp => definition.grasping_through(mass, motion, times)?,
    })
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
