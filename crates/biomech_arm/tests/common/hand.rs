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

/// Hand round H2v: `didomizio2008`'s grips at maximal effort with the wrist
/// at 30° of flexion and neutral, splinted and free, as a percentage of
/// each subject's free neutral maximum: mean (SD) of 10 adults, 5 women and
/// 5 men (equal numbers, so the mean weights the sexes equally; not split
/// by sex), 22.6 (2.8) y, the right hand.
///
/// Protocol (full text): seated, the forearm supported mid-prone, the
/// wrist, hand and dynamometer unsupported (the protocol of `mogk2003`,
/// which the paper cites: elbow 105°); an MIE dynamometer at a 50 mm span,
/// power grip; custom dorsal Plexiglas splints, 12–15 cm long and 4 mm
/// thick, taped across the distal palm and just proximal to the wrist
/// crease, holding 30° of flexion, neutral or 30° of extension with no
/// radioulnar deviation; the 24 trials randomised between splinted and
/// free, postures and efforts; each trial 10 s, its force the mean over
/// 3 s at the target. The maximum: free neutral wrist, the best of efforts
/// repeated until two agreed within 5 %. "Use of a splint did not
/// significantly alter grip force at any target force level."
///
/// Fig. 1's 100 % bars, digitised in hand round H2v from the figure's
/// pixels (`tools/research/h2v/digitise_didomizio2008_fig1.py`; reading
/// within about 0.2 %): splinted neutral 71.73 (9.94), splinted 30° of
/// flexion 55.17 (12.67); free neutral 70.76 (11.89), free flexion 45.42
/// (12.09). Each pair is `(mean, SD)`, neutral first.
pub const DIDOMIZIO_SPLINTED: [(f64, f64); 2] = [(71.73, 9.94), (55.17, 12.67)];

/// [`DIDOMIZIO_SPLINTED`]'s free (unsplinted) pair: the wrist held by the
/// subject.
pub const DIDOMIZIO_FREE: [(f64, f64); 2] = [(70.76, 11.89), (45.42, 12.09)];

/// The loss at 30° of flexion against neutral, from a pair of
/// [`DIDOMIZIO_SPLINTED`] or [`DIDOMIZIO_FREE`] (derived: the ratio of the
/// means; the per-subject losses are not printed). Splinted 23.1 per cent,
/// free 35.8.
pub fn didomizio_loss(pair: [(f64, f64); 2]) -> f64 {
    let [(neutral, _), (flexed, _)] = pair;
    1.0 - flexed / neutral
}

/// The window of a flexed-wrist loss test against `didomizio2008`, in
/// fractions (judged): 0.10, `bhardwaj2011`'s braced window. The loss's
/// own spread is not printed; from the bars' SDs it is 15 to 21 points
/// (derived, first order, for a correlation of 0.5 to 0 between a
/// subject's two grips), so 10 points is the narrower choice.
pub const DIDOMIZIO_WINDOW: f64 = 0.10;
