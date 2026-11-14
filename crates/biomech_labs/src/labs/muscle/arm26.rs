//! The six-muscle Arm26 elbow with its shoulder held still, as constants.
//!
//! A lab cannot read files while it runs, so the numbers it needs are written
//! out here. They are the values OpenSim 4.6 reports for the Arm26 model with
//! its wrapping surfaces removed, recorded in
//! `reference/opensim/arm26-nowrap/g_model_facts.json` (source ids
//! `arm26-osim` and `holzbaur2005`). The model is distributed under CC BY 3.0
//! by the OpenSim Development Team, adapted from a model by Kate Holzbaur.

use biomech::model::{Model, Muscle, Tendon};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::muscle::unit::MuscleParameters;
use biomech::path::{MusclePath, PathPoint};
use nalgebra::{DVector, Matrix3, Vector3};

use super::leverage_kit::model_error;
use crate::LabError;

/// Link indices of the skeleton built by [`loaded_arm`].
pub(super) const HUMERUS: usize = 1;
pub(super) const FOREARM: usize = 2;
/// Distance of the held load from the elbow along the forearm, in metres.
pub(super) const REACH: f64 = 0.35;
/// Downward acceleration of gravity in the model, in m/s².
pub(super) const GRAVITY: f64 = 9.8066;

/// Where the base sits in the world, the shoulder in the base, and the elbow
/// in the upper arm, in metres.
const BASE_IN_WORLD: [f64; 3] = [0.0, 0.8, 0.0];
const SHOULDER_IN_BASE: [f64; 3] = [-0.017545, -0.007, 0.17];
const ELBOW_IN_HUMERUS: [f64; 3] = [0.0061, -0.2904, -0.0123];
/// Direction of the elbow's hinge in the forearm frame.
const ELBOW_AXIS: [f64; 3] = [0.04940001, 0.03660001, 0.99810825];
/// Mass (kg), centre of mass (m) and principal inertias about it (kg·m²).
const HUMERUS_MASS: (f64, [f64; 3], [f64; 3]) = (
    1.864572,
    [0.0, -0.180496, 0.0],
    [0.01481, 0.004551, 0.013193],
);
const FOREARM_MASS: (f64, [f64; 3], [f64; 3]) = (
    1.534315,
    [0.0, -0.181479, 0.0],
    [0.019281, 0.001571, 0.020062],
);
/// Activation and deactivation time constants, in seconds, and the sharpness
/// of the blend between them.
const ACTIVATION: (f64, f64, f64) = (0.015, 0.06, 0.1);

pub(super) struct MuscleData {
    pub name: &'static str,
    /// Newtons.
    pub max_isometric_force: f64,
    /// Metres.
    pub optimal_fiber_length: f64,
    /// Metres.
    pub tendon_slack_length: f64,
    /// Radians.
    pub pennation_at_optimal: f64,
    /// Path points as (link index, position in that link's frame in metres).
    pub points: &'static [(usize, [f64; 3])],
}

pub(super) const MUSCLES: [MuscleData; 6] = [
    MuscleData {
        name: "TRIlong",
        max_isometric_force: 798.52,
        optimal_fiber_length: 0.134,
        tendon_slack_length: 0.143,
        pennation_at_optimal: 0.20943951,
        points: &[
            (0, [-0.05365, -0.01373, 0.14723]),
            (1, [-0.02714, -0.11441, -0.00664]),
            (1, [-0.03184, -0.22637, -0.01217]),
            (1, [-0.01743, -0.26757, -0.01208]),
            (2, [-0.0219, 0.01046, -0.00078]),
        ],
    },
    MuscleData {
        name: "TRIlat",
        max_isometric_force: 624.3,
        optimal_fiber_length: 0.1138,
        tendon_slack_length: 0.098,
        pennation_at_optimal: 0.15707963,
        points: &[
            (1, [-0.00599, -0.12646, 0.00428]),
            (1, [-0.02344, -0.14528, 0.00928]),
            (1, [-0.03184, -0.22637, -0.01217]),
            (1, [-0.01743, -0.26757, -0.01208]),
            (2, [-0.0219, 0.01046, -0.00078]),
        ],
    },
    MuscleData {
        name: "TRImed",
        max_isometric_force: 624.3,
        optimal_fiber_length: 0.1138,
        tendon_slack_length: 0.0908,
        pennation_at_optimal: 0.15707963,
        points: &[
            (1, [-0.00838, -0.13695, -0.00906]),
            (1, [-0.02601, -0.15139, -0.0108]),
            (1, [-0.03184, -0.22637, -0.01217]),
            (1, [-0.01743, -0.26757, -0.01208]),
            (2, [-0.0219, 0.01046, -0.00078]),
        ],
    },
    MuscleData {
        name: "BIClong",
        max_isometric_force: 624.3,
        optimal_fiber_length: 0.1157,
        tendon_slack_length: 0.2723,
        pennation_at_optimal: 0.0,
        points: &[
            (0, [-0.039235, 0.00347, 0.14795]),
            (0, [-0.028945, 0.01391, 0.15639]),
            (1, [0.02131, 0.01793, 0.01028]),
            (1, [0.02378, -0.00511, 0.01201]),
            (1, [0.01345, -0.02827, 0.00136]),
            (1, [0.01068, -0.07736, -0.00165]),
            (1, [0.01703, -0.12125, 0.00024]),
            (1, [0.0228, -0.1754, -0.0063]),
            (2, [0.00751, -0.04839, 0.02179]),
        ],
    },
    MuscleData {
        name: "BICshort",
        max_isometric_force: 435.56,
        optimal_fiber_length: 0.1321,
        tendon_slack_length: 0.1923,
        pennation_at_optimal: 0.0,
        points: &[
            (0, [0.004675, -0.01231, 0.13475]),
            (0, [-0.007075, -0.04004, 0.14507]),
            (1, [0.01117, -0.07576, -0.01101]),
            (1, [0.01703, -0.12125, -0.01079]),
            (1, [0.0228, -0.1754, -0.0063]),
            (2, [0.00751, -0.04839, 0.02179]),
        ],
    },
    MuscleData {
        name: "BRA",
        max_isometric_force: 987.26,
        optimal_fiber_length: 0.0858,
        tendon_slack_length: 0.0535,
        pennation_at_optimal: 0.0,
        points: &[
            (1, [0.0068, -0.1739, -0.0036]),
            (2, [-0.0032, -0.0239, 0.0009]),
        ],
    },
];

/// The arm with its shoulder held at zero elevation, a point load of
/// `load` kilograms on the forearm and viscous damping at the elbow.
pub(super) fn loaded_arm(load: f64, damping: f64) -> Result<Model, LabError> {
    let diagonal = |values: [f64; 3]| Matrix3::from_diagonal(&Vector3::from(values));
    let fixed = |name: &str, parent: Option<usize>, origin: [f64; 3]| LinkSpec {
        name: name.into(),
        parent,
        joint: Joint::Fixed,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::from(origin),
        mass: 0.0,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::zeros(),
    };
    let links = [
        fixed("base", None, BASE_IN_WORLD),
        LinkSpec {
            mass: HUMERUS_MASS.0,
            com: Vector3::from(HUMERUS_MASS.1),
            inertia_about_com: diagonal(HUMERUS_MASS.2),
            ..fixed("upper arm", Some(0), SHOULDER_IN_BASE)
        },
        LinkSpec {
            joint: Joint::Revolute {
                axis: Vector3::from(ELBOW_AXIS).normalize(),
            },
            mass: FOREARM_MASS.0,
            com: Vector3::from(FOREARM_MASS.1),
            inertia_about_com: diagonal(FOREARM_MASS.2),
            ..fixed("forearm", Some(HUMERUS), ELBOW_IN_HUMERUS)
        },
        LinkSpec {
            mass: load,
            ..fixed("load", Some(FOREARM), [0.0, -REACH, 0.0])
        },
    ];
    let skeleton = Multibody::new(&links, Vector3::new(0.0, -GRAVITY, 0.0)).map_err(model_error)?;
    let muscles = MUSCLES
        .iter()
        .map(|data| {
            let points = data
                .points
                .iter()
                .map(|(link, location)| PathPoint {
                    link: *link,
                    location: Vector3::from(*location),
                })
                .collect();
            Ok(Muscle {
                name: data.name.into(),
                parameters: MuscleParameters::new(
                    data.max_isometric_force,
                    data.optimal_fiber_length,
                    data.tendon_slack_length,
                    data.pennation_at_optimal,
                ),
                path: MusclePath::new(points).map_err(model_error)?,
                activation_time: ACTIVATION.0,
                deactivation_time: ACTIVATION.1,
                activation_smoothing: ACTIVATION.2,
            })
        })
        .collect::<Result<Vec<_>, LabError>>()?;
    Model::new(skeleton, muscles, Tendon::Rigid)
        .with_damping(DVector::from_element(1, damping))
        .map_err(model_error)
}
