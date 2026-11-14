//! Link velocities, point Jacobians and multi-axis joints checked against
//! closed-form kinematics.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::f64::consts::FRAC_PI_2;

use biomech::multibody::{compound_joint, Joint, LinkSpec, Multibody};
use biomech::rotation::{angle_sequence, angle_sequence_axes};
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

fn state(values: &[f64]) -> DVector<f64> {
    DVector::from_column_slice(values)
}

fn hinge(parent: Option<usize>, origin: Vector3<f64>) -> LinkSpec {
    LinkSpec {
        name: "link".into(),
        parent,
        joint: Joint::Revolute { axis: Vector3::z() },
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: origin,
        mass: 1.0,
        com: Vector3::new(0.0, -0.1, 0.0),
        inertia_about_com: Matrix3::identity() * 0.01,
    }
}

/// Two hinges about z: lengths 0.3 m and 0.25 m, hanging along −y at zero.
fn planar_arm() -> Result<Multibody, Box<dyn Error>> {
    Ok(Multibody::new(
        &[
            hinge(None, Vector3::zeros()),
            hinge(Some(0), Vector3::new(0.0, -0.3, 0.0)),
        ],
        Vector3::new(0.0, -9.81, 0.0),
    )?)
}

#[test]
fn point_velocity_of_a_planar_arm_matches_the_derivative_of_its_position() -> TestResult {
    let model = planar_arm()?;
    let (l1, l2) = (0.3, 0.25);
    let (q1, q2, w1, w2) = (0.4_f64, 0.9_f64, 1.3, -0.7);
    let velocities = model.velocities(&state(&[q1, q2]), &state(&[w1, w2]))?;
    // Tip position: l1 (sin q1, −cos q1) + l2 (sin(q1+q2), −cos(q1+q2)).
    let expected = Vector3::new(
        l1 * q1.cos() * w1 + l2 * (q1 + q2).cos() * (w1 + w2),
        l1 * q1.sin() * w1 + l2 * (q1 + q2).sin() * (w1 + w2),
        0.0,
    );
    let tip = velocities.point(1, &Vector3::new(0.0, -l2, 0.0))?;
    assert!((tip - expected).norm() < 1e-14);
    // Angular velocities add along the chain.
    assert!((velocities.angular(0)? - Vector3::new(0.0, 0.0, w1)).norm() < 1e-14);
    assert!((velocities.angular(1)? - Vector3::new(0.0, 0.0, w1 + w2)).norm() < 1e-14);
    Ok(())
}

#[test]
fn point_jacobian_agrees_with_finite_differences_of_the_kinematics() -> TestResult {
    let model = planar_arm()?;
    let q = state(&[-0.6, 1.1]);
    let local = Vector3::new(0.02, -0.25, 0.01);
    let jacobian = model.point_jacobian(&q, 1, &local)?;
    let h = 1e-6;
    for column in 0..2 {
        let (mut ahead, mut behind) = (q.clone(), q.clone());
        ahead[column] += h;
        behind[column] -= h;
        let difference = (model.kinematics(&ahead)?.point(1, &local)?
            - model.kinematics(&behind)?.point(1, &local)?)
            / (2.0 * h);
        let found = jacobian.fixed_view::<3, 1>(0, column).into_owned();
        assert!((found - difference).norm() < 1e-9, "column {column}");
    }
    Ok(())
}

fn ball_body() -> LinkSpec {
    LinkSpec {
        name: "arm".into(),
        parent: None,
        joint: Joint::Fixed,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::new(0.1, 0.2, 0.3),
        mass: 2.0,
        com: Vector3::new(0.0, -0.15, 0.0),
        inertia_about_com: Matrix3::from_diagonal(&Vector3::new(0.02, 0.003, 0.02)),
    }
}

#[test]
fn compound_joint_reproduces_the_three_angle_rotation() -> TestResult {
    let axes = [Vector3::z(), -Vector3::x(), Vector3::y()];
    let links = compound_joint(0, &ball_body(), &axes);
    assert_eq!(links.len(), 3);
    assert_eq!(links[0].mass, 0.0);
    assert_eq!(links[1].parent, Some(0));
    assert_eq!(links[2].parent, Some(1));
    let model = Multibody::new(&links, Vector3::zeros())?;
    assert_eq!(model.coordinate_count(), 3);
    let angles = [0.5, -0.8, 1.2];
    let kinematics = model.kinematics(&state(&angles))?;
    let expected = angle_sequence(&axes, &angles);
    assert!((kinematics.rotation(2)? - expected).norm() < 1e-14);
    assert!((kinematics.origin(2)? - Vector3::new(0.1, 0.2, 0.3)).norm() < 1e-15);
    // The joint axes in the world are the columns used for angular velocity.
    let world_axes = angle_sequence_axes(&axes, &angles);
    for link in 0..3 {
        let axis = model.joint_axis(&kinematics, link)?.ok_or("fixed joint")?;
        assert!((axis - world_axes.column(link)).norm() < 1e-14);
    }
    // Angular velocity is the sum of each axis times its rate.
    let rates = [0.3, 0.7, -1.1];
    let omega = model
        .velocities(&state(&angles), &state(&rates))?
        .angular(2)?;
    assert!((omega - world_axes * Vector3::from(rates)).norm() < 1e-14);
    Ok(())
}

#[test]
fn compound_joint_loses_a_turning_direction_at_gimbal_lock() -> TestResult {
    let axes = [Vector3::z(), -Vector3::x(), Vector3::y()];
    let model = Multibody::new(&compound_joint(0, &ball_body(), &axes), Vector3::zeros())?;
    // Middle angle at a quarter turn: the third axis lies along the first,
    // pointing the opposite way, so equal rates on both cancel.
    let q = state(&[0.3, FRAC_PI_2, -0.4]);
    let kinematics = model.kinematics(&q)?;
    let first = model.joint_axis(&kinematics, 0)?.ok_or("fixed joint")?;
    let third = model.joint_axis(&kinematics, 2)?.ok_or("fixed joint")?;
    assert!((first + third).norm() < 1e-14);
    let omega = model.velocities(&q, &state(&[1.0, 0.0, 1.0]))?.angular(2)?;
    assert!(omega.norm() < 1e-14);
    Ok(())
}

#[test]
fn compound_joint_with_inner_links_keeps_parent_indices_consistent() -> TestResult {
    // A hinge first, then a two-axis joint hanging from it.
    let mut body = ball_body();
    body.parent = Some(0);
    body.origin_in_parent = Vector3::new(0.0, -0.3, 0.0);
    let mut links = vec![hinge(None, Vector3::zeros())];
    links.extend(compound_joint(1, &body, &[Vector3::z(), Vector3::y()]));
    assert_eq!(links[1].parent, Some(0));
    assert_eq!(links[2].parent, Some(1));
    let model = Multibody::new(&links, Vector3::zeros())?;
    assert_eq!(model.coordinate_count(), 3);
    // With no axes the body is welded in place.
    let welded = compound_joint(1, &body, &[]);
    assert_eq!(welded.len(), 1);
    assert_eq!(welded[0].joint, Joint::Fixed);
    Ok(())
}
