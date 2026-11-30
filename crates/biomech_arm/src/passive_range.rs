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

/// The part of one tissue body's muscle whose fibres lie beyond the passive
/// curve's measured range, in one shape (tissue round 22, the lead's
/// decision after tissue round 21: flag the cubes as M1 and R43a flag the
/// line muscles; the curve is not changed).
///
/// A body's fibres take their line muscle's curve
/// ([`biomech::tissue::belly::BellyArchitecture::passive`]), but unlike the
/// line muscle a body has a fibre length at every Gauss point of every
/// cube, and a body stretched as a whole can have a few cubes far beyond
/// the measured range while its mean lies within it.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyBeyondMeasured {
    pub body: String,
    /// The muscle's tissue volume (Gauss points with belly fibres, each
    /// weighted by its share of tissue), and the part of it whose fibres are
    /// longer than the measured range, in cubic metres.
    pub muscle_volume: f64,
    pub volume_beyond: f64,
    /// The longest normalised fibre length at any Gauss point.
    pub longest: f64,
    /// The body's passive fibre force over its muscle, and the part of it
    /// carried beyond the measured range, in newtons: the nominal passive
    /// fibre stress times the reference volume, summed, over the belly's
    /// reference length (`Σ w′ V / L_b`, the pull of a uniformly stretched
    /// belly; derived).
    pub passive_force: f64,
    pub passive_force_beyond: f64,
    /// The active fibre force at the body's activation, reckoned the same
    /// way (`Σ w′_act V / L_b`, fibres held still), in newtons: beside the
    /// passive force it says how much of a body's pull its fibres carry.
    pub active_force: f64,
}

impl BodyBeyondMeasured {
    /// The share of the muscle's volume beyond the measured range.
    pub fn volume_share(&self) -> f64 {
        if self.muscle_volume > 0.0 {
            self.volume_beyond / self.muscle_volume
        } else {
            0.0
        }
    }

    /// The flag printed for the body in a shape `when` names, or `None`
    /// when no fibre lies beyond `limit`.
    pub fn flag(&self, when: &str, limit: f64) -> Option<String> {
        (self.volume_beyond > 0.0).then(|| {
            format!(
                "PASSIVE CURVE EXTRAPOLATED: body {} at {when}: {:.1} % of its muscle's volume \
                 ({:.2} of {:.2} cm³) beyond the measured l {limit} (persad2021), longest l = \
                 {:.3}; passive fibre force {:.1} N, of which {:.1} N ({:.0} %) on the \
                 extrapolated curve",
                self.body,
                100.0 * self.volume_share(),
                self.volume_beyond * 1e6,
                self.muscle_volume * 1e6,
                self.longest,
                self.passive_force,
                self.passive_force_beyond,
                if self.passive_force > 0.0 {
                    100.0 * self.passive_force_beyond / self.passive_force
                } else {
                    0.0
                }
            )
        })
    }
}

/// How much of body `index` of `bodies`, in its present shape at
/// `activation`, lies beyond the normalised fibre length `limit`
/// ([`measured_to`]).
pub fn body_beyond_measured(
    bodies: &crate::tissue_arm::TissueArm,
    index: usize,
    activation: f64,
    limit: f64,
) -> Result<BodyBeyondMeasured, biomech::tissue::stress::StressError> {
    use biomech::tissue::stress::StressError;
    let missing = StressError::WrongLength {
        expected: bodies.bodies.len(),
        found: index,
    };
    let (Some(info), Some(body)) = (bodies.bodies.get(index), bodies.tissue.body(index)) else {
        return Err(missing);
    };
    let solid = &body.solid;
    let x = bodies.tissue.positions(index);
    let mut per_body = vec![0.0; bodies.bodies.len()];
    per_body[index] = activation;
    let groups = bodies.activations(&per_body);
    let activations = groups.get(index).ok_or(missing)?;
    let sampled = biomech::tissue::stress::sample(solid, x, activations, None)?;
    let mut found = BodyBeyondMeasured {
        body: info.name.clone(),
        muscle_volume: 0.0,
        volume_beyond: 0.0,
        longest: 0.0,
        passive_force: 0.0,
        passive_force_beyond: 0.0,
        active_force: 0.0,
    };
    for (element, raw) in sampled.elements.iter().enumerate() {
        let Some(Some(law)) = info.fibres.get(element) else {
            continue;
        };
        let volumes = solid.point_volumes(element);
        for (point, volume) in raw.points.iter().zip(volumes) {
            let Some(fibre) = point.fibre.as_ref() else {
                continue;
            };
            let length = law.norm_length(fibre.stretch);
            let force = fibre.nominal_passive * volume / info.facts.belly;
            found.muscle_volume += volume;
            found.passive_force += force;
            found.active_force += fibre.nominal_active * volume / info.facts.belly;
            found.longest = found.longest.max(length);
            if length > limit {
                found.volume_beyond += volume;
                found.passive_force_beyond += force;
            }
        }
    }
    Ok(found)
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
