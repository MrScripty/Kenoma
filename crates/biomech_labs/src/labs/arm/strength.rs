//! The largest isometric torque the arm's muscles can hold about one joint
//! coordinate in one pose, shared by the labs that report strength.

use biomech::muscle::unit::MuscleError;
use biomech_arm::Arm;
use nalgebra::DVector;

use biomech_arm::strength::VOLUNTARY;

use super::support::{cite, muscle_paths, skeleton_error, words};
use crate::view::Source;
use crate::LabError;

/// The activation of a muscle at rest: the lowest the muscle model accepts.
const RESTING: f64 = 0.01;

/// The activation of a muscle that turns the joint the asked way in a
/// maximal voluntary effort: a person activates a prime mover to 0.96 of
/// what electrical stimulation reaches (`arney2025`; `strength::VOLUNTARY`,
/// as the weight-curl lab's controller is capped since the cleanup pass).
/// The labs that use [`strength`] stand for voluntary efforts: a grip, an
/// elbow's or a person's largest held moment.
pub(super) const EFFORT: f64 = VOLUNTARY;

/// Cites the voluntary ceiling in a lab's sources.
pub(super) fn cite_voluntary(sources: &mut Vec<Source>) {
    cite(
        sources,
        "arney2025",
        "Voluntary activation: in a maximal effort the muscles are at 0.96, not fully active.",
    );
}

/// What one muscle does about the coordinate in one pose.
#[derive(Clone, Debug)]
pub(super) struct Lever {
    pub(super) name: String,
    /// Moment arm about the coordinate, in metres; positive turns it the
    /// positive way.
    pub(super) moment_arm: f64,
    /// Torque about the coordinate at the voluntary ceiling ([`EFFORT`])
    /// and at rest, in newton metres, positive the positive way.
    pub(super) active: f64,
    pub(super) resting: f64,
}

/// The strength about one coordinate in one pose.
#[derive(Clone, Debug, Default)]
pub(super) struct Strength {
    /// Largest torque the positive way and the negative way, both as
    /// positive numbers, in newton metres.
    pub(super) positive: f64,
    pub(super) negative: f64,
    /// Every muscle that crosses the coordinate, in model order.
    pub(super) levers: Vec<Lever>,
}

/// Largest isometric torque about the coordinate `index` in pose `q`, each
/// way: the muscles that turn it that way at the voluntary ceiling
/// ([`EFFORT`], 0.96), the ones that turn it the other way at rest, each
/// with its tendon stretched until it balances its fibres.
pub(super) fn strength(arm: &Arm, index: usize, q: &DVector<f64>) -> Result<Strength, LabError> {
    let kinematics = arm.model.skeleton().kinematics(q).map_err(skeleton_error)?;
    let mut found = Strength::default();
    for (muscle, path) in arm
        .model
        .muscles()
        .iter()
        .zip(muscle_paths(arm, q, &kinematics))
    {
        let path = path.map_err(|reason| {
            LabError::Model(format!("the path of {}: {reason}", words(&muscle.name)))
        })?;
        let moment_arm = path.moment_arms.get(index).copied().unwrap_or(0.0);
        // A muscle that does not cross the coordinate has no say in its
        // strength.
        if moment_arm.abs() < 1e-9 {
            continue;
        }
        let pull =
            |activation: f64| match muscle.parameters.equilibrium(path.length, 0.0, activation) {
                Ok(state) => Ok(state.tendon_force),
                // Shorter than its tendon: the muscle hangs slack and pulls on nothing.
                Err(MuscleError::TooShort { .. }) => Ok(0.0),
                Err(error) => Err(LabError::Model(format!("{}: {error}", words(&muscle.name)))),
            };
        let lever = Lever {
            name: muscle.name.clone(),
            moment_arm,
            active: moment_arm * pull(EFFORT)?,
            resting: moment_arm * pull(RESTING)?,
        };
        if moment_arm > 0.0 {
            found.positive += lever.active;
            found.negative -= lever.resting;
        } else {
            found.negative -= lever.active;
            found.positive += lever.resting;
        }
        found.levers.push(lever);
    }
    Ok(found)
}
