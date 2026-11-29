//! Where the line muscles' passive curve is measured, and the poses that
//! take a muscle beyond it (passive round M2, the lead's decision after
//! R43a, 2026-11-29).
//!
//! The arm's passive force–length curve (`persad2021`; `spec.toml`
//! `[fibre_dynamics.passive]`) was measured in one human whole muscle up to
//! a normalised fibre length l of 1.344 (3.63 µm / 2.7 µm). No human
//! whole-muscle passive force has been measured beyond it, for any muscle
//! (R43a section 2.1). Beyond it the curve is an extrapolation and rises
//! steeply: 1 F0 at l 1.50, 5 F0 at 1.58.
//!
//! The decision is to flag, not to fit. The curve is neither capped nor
//! refitted nor given another tail. Instead every test or recording that
//! puts a muscle beyond the measured range prints a flag naming the muscle,
//! the pose and its l, so that a reader knows which numbers rest on the
//! extrapolation. Real arm muscles do reach it at their joint limits, as
//! measured during surgery (ECRB 1.41–1.43, brachioradialis 1.42, FCU
//! 1.54–1.56), so a flag marks an unmeasured force, not a modelling error.

use biomech::model::{Muscle, Tendon};
use biomech::muscle::unit::{MuscleError, MuscleState};
use nalgebra::DVector;

use crate::{Arm, ArmError};

/// How a flagged fibre length was reckoned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reckoning {
    /// The tendon at its slack length: the fibres take the whole path
    /// beyond it.
    RigidTendon,
    /// The tendon stretched until it carries what the relaxed fibres do.
    TendonInBalance,
    /// The stretched tendon has no balance below the muscle model's search
    /// limit (5 F0): the rigid-tendon length is given, an upper bound.
    NoBalanceRigidBound,
}

/// One muscle beyond the measured range in one pose.
#[derive(Clone, Debug, PartialEq)]
pub struct BeyondMeasured {
    pub muscle: String,
    /// Fibre length over optimal fibre length, relaxed (activation 0).
    pub fibre_length: f64,
    /// The relaxed muscle's tension along its tendon, in newtons, and the
    /// same over its peak isometric force; `None` when it has no balance.
    pub tension: Option<(f64, f64)>,
    pub reckoned: Reckoning,
}

/// The longest normalised fibre length the arm's passive curve was measured
/// at, when its curve is a measurement's.
pub fn measured_to(arm: &Arm) -> Option<f64> {
    arm.definition.fibres.passive.measured_to
}

/// Every muscle whose relaxed fibres are longer than the curve's measured
/// range in pose `q`, reckoned with `tendon` (the reckoning of the test that
/// asks). Empty when the arm's curve has no measured range.
pub fn beyond_measured(
    arm: &Arm,
    q: &DVector<f64>,
    tendon: Tendon,
) -> Result<Vec<BeyondMeasured>, ArmError> {
    let Some(limit) = measured_to(arm) else {
        return Ok(Vec::new());
    };
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let mut beyond = Vec::new();
    for muscle in arm.model.muscles() {
        let path = muscle
            .path
            .state_in(skeleton, q, &kinematics)
            .map_err(|source| ArmError::Path {
                muscle: muscle.name.clone(),
                source,
            })?;
        let Some(found) = relaxed(muscle, path.length, tendon) else {
            continue;
        };
        if found.fibre_length > limit {
            beyond.push(found);
        }
    }
    Ok(beyond)
}

/// The relaxed state of one muscle at muscle–tendon length `length`; `None`
/// when the path is shorter than its tendon (slack).
fn relaxed(muscle: &Muscle, length: f64, tendon: Tendon) -> Option<BeyondMeasured> {
    let parameters = &muscle.parameters;
    let found = |state: MuscleState, reckoned| BeyondMeasured {
        muscle: muscle.name.clone(),
        fibre_length: state.norm_fiber_length,
        tension: Some((
            state.tendon_force,
            state.tendon_force / parameters.max_isometric_force,
        )),
        reckoned,
    };
    let rigid = parameters.rigid_tendon(length, 0.0, 0.0);
    match tendon {
        Tendon::Rigid => rigid.ok().map(|state| found(state, Reckoning::RigidTendon)),
        Tendon::Stretchy => match parameters.equilibrium(length, 0.0, 0.0) {
            Ok(state) => Some(found(state, Reckoning::TendonInBalance)),
            Err(MuscleError::TooShort { .. }) => None,
            Err(_) => rigid.ok().map(|state| BeyondMeasured {
                tension: None,
                ..found(state, Reckoning::NoBalanceRigidBound)
            }),
        },
    }
}

/// The flag printed for one muscle in one pose (`pose` says which, in the
/// test's own words).
pub fn flag(beyond: &BeyondMeasured, pose: &str, limit: f64) -> String {
    let how = match (beyond.reckoned, beyond.tension) {
        (Reckoning::NoBalanceRigidBound, _) | (_, None) => {
            "rigid-tendon length, an upper bound: the stretched tendon has no balance \
             below 5 F0"
                .to_string()
        }
        (Reckoning::RigidTendon, Some((newtons, share))) => {
            format!("rigid tendon; relaxed tension {newtons:.1} N, {share:.2} F0")
        }
        (Reckoning::TendonInBalance, Some((newtons, share))) => {
            format!("tendon in balance; relaxed tension {newtons:.1} N, {share:.2} F0")
        }
    };
    format!(
        "PASSIVE CURVE EXTRAPOLATED: {} at {pose}: l = {:.3}, beyond the measured {limit} \
         (persad2021) ({how})",
        beyond.muscle, beyond.fibre_length
    )
}

/// The flags for pose `q`, one line per muscle beyond the measured range
/// (none when every muscle is within it or the curve has no measured range).
pub fn flags(
    arm: &Arm,
    q: &DVector<f64>,
    tendon: Tendon,
    pose: &str,
) -> Result<Vec<String>, ArmError> {
    let Some(limit) = measured_to(arm) else {
        return Ok(Vec::new());
    };
    Ok(beyond_measured(arm, q, tendon)?
        .iter()
        .map(|beyond| flag(beyond, pose, limit))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_arm_records_persad_2021s_measured_range() -> Result<(), ArmError> {
        // 3.63 µm over the 2.7 µm the fibre lengths are normalised to.
        let arm = Arm::atlas(Tendon::Rigid)?;
        assert_eq!(measured_to(&arm), Some(1.344));
        Ok(())
    }

    #[test]
    fn a_curve_with_no_measured_range_flags_nothing() -> Result<(), ArmError> {
        let mut arm = Arm::atlas(Tendon::Rigid)?;
        arm.definition.fibres.passive.measured_to = None;
        let mut q = arm.reference_pose();
        if let Some(wrist) = arm.coordinate("wrist_flexion") {
            q[wrist] = arm.coordinates[wrist].range[1];
        }
        assert!(flags(&arm, &q, Tendon::Rigid, "wrist fully flexed")?.is_empty());
        Ok(())
    }

    #[test]
    fn a_flag_names_the_muscle_the_pose_and_its_length() {
        let beyond = BeyondMeasured {
            muscle: "extensor_indicis".into(),
            fibre_length: 1.58,
            tension: None,
            reckoned: Reckoning::NoBalanceRigidBound,
        };
        let line = flag(&beyond, "wrist flexed 60°", 1.344);
        assert!(line.contains("extensor_indicis"));
        assert!(line.contains("wrist flexed 60°"));
        assert!(line.contains("l = 1.580"));
        assert!(line.contains("upper bound"));
    }
}
