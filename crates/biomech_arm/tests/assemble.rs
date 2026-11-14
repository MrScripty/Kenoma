//! Assembling an arm from a definition: the reference pose is reproduced
//! exactly and coordinates are anatomical angles.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::{Arm, ArmError};
use nalgebra::{DVector, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// A fixed upper arm hanging down and a forearm on a two-turn joint (flexion
/// about −x, then twist about the forearm's own length), given in a pose with
/// the elbow already flexed 30° and no twist. One muscle crosses the joint.
fn two_bodies() -> serde_json::Value {
    let (sin, cos) = 30.0_f64.to_radians().sin_cos();
    // Forearm direction in the reference pose: down, swung forward (−y) by 30°.
    let along = [0.0, -sin, -cos];
    let at = |distance: f64| [0.0, along[1] * distance, 1.0 + along[2] * distance];
    serde_json::json!({
        "schema": 1,
        "name": "two bodies",
        "subject": {"stature_m": 1.7, "body_mass_kg": 70.0, "description": "test"},
        "gravity": [0.0, 0.0, -9.81],
        "activation": {"activation_time_s": 0.015, "deactivation_time_s": 0.06, "smoothing": 10.0, "source": "test"},
        "bodies": [
            {"name": "upper", "parent": null, "joint_centre": [0.0, 0.0, 1.3], "joints": [],
             "mass": 2.0, "centre_of_mass": [0.0, 0.0, 1.15],
             "inertia": [[0.01, 0.0, 0.0], [0.0, 0.01, 0.0], [0.0, 0.0, 0.002]]},
            {"name": "fore", "parent": "upper", "joint_centre": [0.0, 0.0, 1.0],
             "joints": [
                {"coordinate": "flexion", "axis": [-1.0, 0.0, 0.0], "reference_angle": 30.0_f64.to_radians(), "range": [0.0, 2.6]},
                {"coordinate": "twist", "axis": along, "reference_angle": 0.0, "range": [-1.5, 1.5]}
             ],
             "mass": 1.5, "centre_of_mass": at(0.12),
             "inertia": [[0.008, 0.0, 0.0], [0.0, 0.008, 0.0], [0.0, 0.0, 0.001]]}
        ],
        "muscles": [
            {"name": "flexor", "peak_force": 500.0, "optimal_fibre_length": 0.12,
             "tendon_slack_length": 0.2, "pennation": 0.0,
             "points": [
                {"body": "upper", "at": [0.0, -0.03, 1.25]},
                {"body": "fore", "at": [0.0, along[1] * 0.05 - 0.01, 1.0 + along[2] * 0.05]}
             ]}
        ]
    })
}

fn arm(value: serde_json::Value) -> Result<Arm, ArmError> {
    let definition: ArmDefinition = serde_json::from_value(value)?;
    Arm::assemble(definition, Tendon::Rigid)
}

#[test]
fn the_reference_angles_reproduce_the_reference_pose() -> TestResult {
    let arm = arm(two_bodies())?;
    assert_eq!(arm.coordinates.len(), 2);
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(&arm.reference_pose())?;
    for body in &arm.bodies {
        assert!((kinematics.rotation(body.link)? - nalgebra::Matrix3::identity()).norm() < 1e-14);
        assert!((kinematics.origin(body.link)? - body.reference_origin).norm() < 1e-14);
    }
    // The muscle's length in the reference pose is the straight distance
    // between its two points as written in the definition.
    let muscle = &arm.model.muscles()[0];
    let state = muscle.path.state(skeleton, &arm.reference_pose())?;
    let points = &arm.definition.muscles[0].points;
    let expected = (Vector3::from(points[1].at) - Vector3::from(points[0].at)).norm();
    assert!((state.length - expected).abs() < 1e-14);
    Ok(())
}

#[test]
fn coordinates_are_anatomical_angles() -> TestResult {
    let arm = arm(two_bodies())?;
    let fore = arm.body("fore").ok_or("no forearm")?;
    let wrist_in_reference = Vector3::new(
        0.0,
        -0.25 * 30.0_f64.to_radians().sin(),
        1.0 - 0.25 * 30.0_f64.to_radians().cos(),
    );
    let skeleton = arm.model.skeleton();
    // Flexion 0: the forearm hangs straight down below the elbow.
    let straight = skeleton.kinematics(&DVector::from_vec(vec![0.0, 0.0]))?;
    let wrist = arm.carried(fore, &wrist_in_reference, &straight)?;
    assert!((wrist - Vector3::new(0.0, 0.0, 0.75)).norm() < 1e-14);
    // Flexion 90°: the forearm points straight forward (−y).
    let right_angle = skeleton.kinematics(&DVector::from_vec(vec![90.0_f64.to_radians(), 0.0]))?;
    let wrist = arm.carried(fore, &wrist_in_reference, &right_angle)?;
    assert!((wrist - Vector3::new(0.0, -0.25, 1.0)).norm() < 1e-14);
    // Twist turns a point beside the forearm about the forearm, and leaves a
    // point on its axis where it was.
    let beside = wrist_in_reference + Vector3::new(0.02, 0.0, 0.0);
    let twisted = skeleton.kinematics(&DVector::from_vec(vec![30.0_f64.to_radians(), 1.0]))?;
    assert!(
        (arm.carried(fore, &wrist_in_reference, &twisted)? - wrist_in_reference).norm() < 1e-14
    );
    let moved = arm.carried(fore, &beside, &twisted)?;
    assert!(((moved - wrist_in_reference).norm() - 0.02).abs() < 1e-14);
    assert!((moved - beside).norm() > 0.015);
    // The flexor has a positive flexion moment arm.
    let state = arm.model.muscles()[0]
        .path
        .state(skeleton, &arm.reference_pose())?;
    assert!(state.moment_arms[0] > 0.01);
    Ok(())
}

#[test]
fn mistakes_in_a_definition_are_typed_errors() -> TestResult {
    let mut wrong_parent = two_bodies();
    wrong_parent["bodies"][1]["parent"] = "shoulder".into();
    assert!(matches!(
        arm(wrong_parent),
        Err(ArmError::UnknownParent { .. })
    ));

    let mut long_axis = two_bodies();
    long_axis["bodies"][1]["joints"][0]["axis"] = serde_json::json!([-2.0, 0.0, 0.0]);
    assert!(matches!(arm(long_axis), Err(ArmError::AxisNotUnit { .. })));

    let mut outside = two_bodies();
    outside["bodies"][1]["joints"][0]["range"] = serde_json::json!([1.0, 2.0]);
    assert!(matches!(
        arm(outside),
        Err(ArmError::ReferenceOutsideRange { .. })
    ));

    let mut unknown_body = two_bodies();
    unknown_body["muscles"][0]["points"][1]["body"] = "hand".into();
    assert!(matches!(
        arm(unknown_body),
        Err(ArmError::UnknownBody { .. })
    ));

    let mut no_force = two_bodies();
    no_force["muscles"][0]["peak_force"] = 0.0.into();
    assert!(matches!(arm(no_force), Err(ArmError::NotPositive { .. })));

    let mut newer = two_bodies();
    newer["schema"] = 2.into();
    assert!(matches!(arm(newer), Err(ArmError::Schema { found: 2 })));

    let mut misspelt = two_bodies();
    misspelt["bodies"][0]["mas"] = 1.0.into();
    assert!(matches!(arm(misspelt), Err(ArmError::Parse(_))));
    Ok(())
}
