//! Driven joint coordinates checked against mechanics: a driven joint is an
//! ideal constraint, so the reduced dynamics must conserve energy, the mass
//! matrix must give the kinetic energy, and joint forces from link forces
//! must equal minus the rate of change of potential energy.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::sync::Arc;

use biomech::drive::{Drive, Driven};
use biomech::multibody::{Joint, LinkSpec, Multibody, MultibodyError};
use nalgebra::{DVector, Matrix3, Vector3, Vector6};

type TestResult = Result<(), Box<dyn Error>>;

/// `φ = a q₀ + b sin q₁`, a smooth function of both free coordinates.
#[derive(Debug)]
struct Wavy {
    a: f64,
    b: f64,
}

impl Drive for Wavy {
    fn drive(&self, q: &DVector<f64>, qd: &DVector<f64>) -> Driven {
        Driven {
            value: self.a * q[0] + self.b * q[1].sin(),
            gradient: DVector::from_column_slice(&[self.a, self.b * q[1].cos()]),
            curvature: -self.b * q[1].sin() * qd[1] * qd[1],
        }
    }
}

fn link(
    name: &str,
    parent: Option<usize>,
    joint: Joint,
    origin: Vector3<f64>,
    mass: f64,
) -> LinkSpec {
    LinkSpec {
        name: name.into(),
        parent,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: origin,
        mass,
        com: Vector3::new(0.1, -0.2, 0.05),
        inertia_about_com: Matrix3::from_diagonal(&Vector3::new(0.01, 0.02, 0.015)),
    }
}

/// Three links: a hinge (free), a slide (driven), a hinge about another
/// axis (free).
fn skeleton() -> Result<Multibody, MultibodyError> {
    Multibody::new(
        &[
            link(
                "a",
                None,
                Joint::Revolute { axis: Vector3::z() },
                Vector3::zeros(),
                1.2,
            ),
            link(
                "b",
                Some(0),
                Joint::Prismatic { axis: Vector3::x() },
                Vector3::new(0.0, -0.3, 0.0),
                0.7,
            ),
            link(
                "c",
                Some(1),
                Joint::Revolute { axis: Vector3::x() },
                Vector3::new(0.1, -0.25, 0.0),
                0.9,
            ),
        ],
        Vector3::new(0.0, -9.81, 0.0),
    )?
    .with_drives(vec![(
        1,
        Arc::new(Wavy { a: 0.05, b: 0.08 }) as Arc<dyn Drive>,
    )])
}

fn total_energy(
    model: &Multibody,
    q: &DVector<f64>,
    qd: &DVector<f64>,
) -> Result<f64, MultibodyError> {
    Ok(model.kinetic_energy(q, qd)? + model.potential_energy(q)?)
}

#[test]
fn a_driven_joint_leaves_only_the_free_coordinates() -> TestResult {
    let model = skeleton()?;
    assert_eq!(model.coordinate_count(), 2);
    assert_eq!(model.coordinate_of(0), Some(0));
    assert_eq!(model.coordinate_of(1), None);
    assert_eq!(model.coordinate_of(2), Some(1));
    let q = DVector::from_column_slice(&[0.3, -0.7]);
    let full = model.full_configuration(&q)?;
    assert!((full[2] - (0.05 * 0.3 + 0.08 * (-0.7_f64).sin())).abs() < 1e-15);
    // A link cannot be driven twice.
    assert!(model
        .with_drives(vec![(
            1,
            Arc::new(Wavy { a: 1.0, b: 0.0 }) as Arc<dyn Drive>
        )])
        .is_err());
    Ok(())
}

#[test]
fn the_mass_matrix_gives_the_kinetic_energy() -> TestResult {
    let model = skeleton()?;
    let q = DVector::from_column_slice(&[0.4, 1.1]);
    let qd = DVector::from_column_slice(&[-1.3, 0.8]);
    let from_matrix = 0.5 * qd.dot(&(model.mass_matrix(&q)? * &qd));
    let summed = model.kinetic_energy(&q, &qd)?;
    assert!(
        (from_matrix - summed).abs() < 1e-13 * summed,
        "{from_matrix} {summed}"
    );
    Ok(())
}

#[test]
fn unforced_motion_keeps_its_energy() -> TestResult {
    // With no joint force the energy's rate, (∂E/∂q) q̇ + (∂E/∂q̇) q̈, is zero.
    let model = skeleton()?;
    let q = DVector::from_column_slice(&[0.4, 1.1]);
    let qd = DVector::from_column_slice(&[-1.3, 0.8]);
    let qdd = model.forward_dynamics(&q, &qd, &DVector::zeros(2), &[])?;
    let h = 1e-6;
    let mut rate = 0.0;
    for j in 0..2 {
        let mut step = DVector::zeros(2);
        step[j] = h;
        let dq = (total_energy(&model, &(&q + &step), &qd)?
            - total_energy(&model, &(&q - &step), &qd)?)
            / (2.0 * h);
        let dqd = (total_energy(&model, &q, &(&qd + &step))?
            - total_energy(&model, &q, &(&qd - &step))?)
            / (2.0 * h);
        rate += dq * qd[j] + dqd * qdd[j];
    }
    let scale = model.kinetic_energy(&q, &qd)?;
    assert!(rate.abs() < 1e-7 * scale.max(1.0), "energy rate {rate}");
    Ok(())
}

#[test]
fn link_forces_act_through_the_drive() -> TestResult {
    // A constant world force on the last link's point: its joint forces are
    // minus the rate of change of its potential `-F·x` with each coordinate.
    let model = skeleton()?;
    let q = DVector::from_column_slice(&[0.4, 1.1]);
    let local = Vector3::new(0.05, -0.1, 0.02);
    let force = Vector3::new(3.0, -1.0, 2.0);
    let work = |q: &DVector<f64>| -> Result<f64, MultibodyError> {
        Ok(force.dot(&model.kinematics(q)?.point(2, &local)?))
    };
    let kinematics = model.kinematics(&q)?;
    let mut external = vec![Vector6::zeros(); model.link_count()];
    external[2] = kinematics.force_on_link(2, &force, &kinematics.point(2, &local)?)?;
    let tau = model.generalized_force(&q, &external)?;
    let h = 1e-6;
    for j in 0..2 {
        let mut step = DVector::zeros(2);
        step[j] = h;
        let numeric = (work(&(&q + &step))? - work(&(&q - &step))?) / (2.0 * h);
        assert!((tau[j] - numeric).abs() < 1e-8, "{j}: {} {numeric}", tau[j]);
    }
    Ok(())
}
