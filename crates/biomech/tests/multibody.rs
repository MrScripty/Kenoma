//! Rigid-skeleton dynamics checked against closed-form mechanics.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::f64::consts::PI;

use biomech::integrate::rk4_step;
use biomech::multibody::{Joint, LinkSpec, Multibody, MultibodyError};
use nalgebra::{DMatrix, DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

const G: f64 = 9.81;

fn gravity() -> Vector3<f64> {
    Vector3::new(0.0, -G, 0.0)
}

/// A point mass `mass` hanging `length` below a hinge about the z axis.
fn pendulum_link(parent: Option<usize>, origin: Vector3<f64>, mass: f64, length: f64) -> LinkSpec {
    LinkSpec {
        name: format!("link{}", parent.map_or(0, |p| p + 1)),
        parent,
        joint: Joint::Revolute { axis: Vector3::z() },
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: origin,
        mass,
        com: Vector3::new(0.0, -length, 0.0),
        inertia_about_com: Matrix3::zeros(),
    }
}

fn state(values: &[f64]) -> DVector<f64> {
    DVector::from_column_slice(values)
}

/// Complete elliptic integral of the first kind by the arithmetic–geometric mean.
fn elliptic_k(k: f64) -> f64 {
    let (mut a, mut b) = (1.0, (1.0 - k * k).sqrt());
    for _ in 0..40 {
        (a, b) = (0.5 * (a + b), (a * b).sqrt());
    }
    PI / (2.0 * a)
}

#[test]
fn pendulum_acceleration_matches_the_textbook_equation() -> TestResult {
    let (mass, length) = (1.7, 0.42);
    let model = Multibody::new(
        &[pendulum_link(None, Vector3::zeros(), mass, length)],
        gravity(),
    )?;
    for angle in [-1.2, -0.3, 0.0, 0.5, 2.0] {
        let qdd = model.forward_dynamics(&state(&[angle]), &state(&[0.7]), &state(&[0.0]), &[])?;
        assert!((qdd[0] + G / length * angle.sin()).abs() < 1e-12);
    }
    Ok(())
}

#[test]
fn large_amplitude_pendulum_period_matches_the_elliptic_integral() -> TestResult {
    let length = 0.35;
    let model = Multibody::new(
        &[pendulum_link(None, Vector3::zeros(), 2.0, length)],
        gravity(),
    )?;
    let amplitude: f64 = 2.0; // radians: far outside the small-angle regime
    let exact = 4.0 * (length / G).sqrt() * elliptic_k((amplitude / 2.0).sin());

    let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, MultibodyError> {
        let qdd = model.forward_dynamics(&state(&[y[0]]), &state(&[y[1]]), &state(&[0.0]), &[])?;
        Ok(state(&[y[1], qdd[0]]))
    };
    // Released from rest at +amplitude, the pendulum next comes to rest on the
    // same side after one period: find the second downward zero crossing of velocity.
    let h = 1e-4;
    let (mut t, mut y) = (0.0, state(&[amplitude, 0.0]));
    let mut crossings = Vec::new();
    while crossings.len() < 2 && t < 5.0 {
        let next = rk4_step(&mut derivative, t, &y, h)?;
        if y[1] < 0.0 && next[1] >= 0.0 || y[1] > 0.0 && next[1] <= 0.0 {
            // Linear interpolation of the velocity zero inside the step.
            crossings.push(t + h * y[1] / (y[1] - next[1]));
        }
        (t, y) = (t + h, next);
    }
    let period = crossings
        .get(1)
        .ok_or("pendulum did not complete a period")?;
    assert!(
        (period - exact).abs() < 1e-6,
        "simulated {period}, exact {exact}"
    );
    Ok(())
}

#[test]
fn double_pendulum_matches_its_lagrangian_equations() -> TestResult {
    // Point masses m1, m2 on massless rods l1, l2; q1 from the downward vertical,
    // q2 relative to the first rod (Goldstein, Classical Mechanics, double pendulum).
    let (m1, m2, l1, l2) = (1.3, 0.8, 0.31, 0.27);
    let model = Multibody::new(
        &[
            pendulum_link(None, Vector3::zeros(), m1, l1),
            pendulum_link(Some(0), Vector3::new(0.0, -l1, 0.0), m2, l2),
        ],
        gravity(),
    )?;
    let cases: [(f64, f64, f64, f64); 3] = [
        (0.4, -0.9, 1.1, -2.3),
        (-1.3, 2.1, 0.2, 3.0),
        (2.6, 0.3, -1.7, 0.4),
    ];
    for (q1, q2, w1, w2) in cases {
        let (c2, s2) = (q2.cos(), q2.sin());
        let expected_mass = DMatrix::from_row_slice(
            2,
            2,
            &[
                (m1 + m2) * l1 * l1 + m2 * l2 * l2 + 2.0 * m2 * l1 * l2 * c2,
                m2 * l2 * l2 + m2 * l1 * l2 * c2,
                m2 * l2 * l2 + m2 * l1 * l2 * c2,
                m2 * l2 * l2,
            ],
        );
        let expected_bias = state(&[
            -m2 * l1 * l2 * s2 * (2.0 * w1 * w2 + w2 * w2)
                + (m1 + m2) * G * l1 * q1.sin()
                + m2 * G * l2 * (q1 + q2).sin(),
            m2 * l1 * l2 * s2 * w1 * w1 + m2 * G * l2 * (q1 + q2).sin(),
        ]);
        let (q, qd) = (state(&[q1, q2]), state(&[w1, w2]));
        let mass = model.mass_matrix(&q)?;
        let bias = model.inverse_dynamics(&q, &qd, &state(&[0.0, 0.0]), &[])?;
        assert!((mass - expected_mass).norm() < 1e-12);
        assert!((bias - expected_bias).norm() < 1e-12);
    }
    Ok(())
}

/// Three links with non-parallel axes, offset joints and full inertia tensors.
fn spatial_chain() -> Result<Multibody, MultibodyError> {
    let tilt = biomech::spatial::rotation_about(&Vector3::new(0.6, 0.0, 0.8), 0.5);
    let inertia =
        |a: f64, b: f64, c: f64| Matrix3::new(a, 0.002, -0.001, 0.002, b, 0.003, -0.001, 0.003, c);
    Multibody::new(
        &[
            LinkSpec {
                name: "upper".into(),
                parent: None,
                joint: Joint::Revolute { axis: Vector3::z() },
                rotation_in_parent: Matrix3::identity(),
                origin_in_parent: Vector3::new(0.1, 0.2, -0.05),
                mass: 2.1,
                com: Vector3::new(0.02, -0.14, 0.01),
                inertia_about_com: inertia(0.02, 0.004, 0.021),
            },
            LinkSpec {
                name: "fore".into(),
                parent: Some(0),
                joint: Joint::Revolute { axis: Vector3::x() },
                rotation_in_parent: tilt,
                origin_in_parent: Vector3::new(0.0, -0.3, 0.02),
                mass: 1.2,
                com: Vector3::new(-0.01, -0.11, 0.03),
                inertia_about_com: inertia(0.008, 0.002, 0.009),
            },
            LinkSpec {
                name: "slider".into(),
                parent: Some(1),
                joint: Joint::Prismatic {
                    axis: Vector3::new(0.0, 0.6, 0.8),
                },
                rotation_in_parent: tilt.transpose(),
                origin_in_parent: Vector3::new(0.03, -0.25, 0.0),
                mass: 0.5,
                com: Vector3::new(0.0, -0.04, 0.02),
                inertia_about_com: inertia(0.001, 0.0006, 0.0012),
            },
        ],
        Vector3::new(0.3, -9.7, 1.1),
    )
}

#[test]
fn kinetic_energy_from_links_equals_the_mass_matrix_form() -> TestResult {
    let model = spatial_chain()?;
    let (q, qd) = (state(&[0.7, -1.1, 0.08]), state(&[1.9, -0.6, 0.4]));
    let by_links = model.kinetic_energy(&q, &qd)?;
    let by_matrix = 0.5 * (qd.transpose() * model.mass_matrix(&q)? * &qd)[(0, 0)];
    assert!((by_links - by_matrix).abs() < 1e-12);
    Ok(())
}

#[test]
fn total_energy_is_conserved_by_a_free_spatial_chain() -> TestResult {
    let model = spatial_chain()?;
    let n = model.coordinate_count();
    let zero = DVector::zeros(n);
    let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, MultibodyError> {
        let (q, qd) = (y.rows(0, n).into_owned(), y.rows(n, n).into_owned());
        let qdd = model.forward_dynamics(&q, &qd, &zero, &[])?;
        let mut dy = DVector::zeros(2 * n);
        dy.rows_mut(0, n).copy_from(&qd);
        dy.rows_mut(n, n).copy_from(&qdd);
        Ok(dy)
    };
    let energy = |y: &DVector<f64>| -> Result<f64, MultibodyError> {
        let (q, qd) = (y.rows(0, n).into_owned(), y.rows(n, n).into_owned());
        Ok(model.kinetic_energy(&q, &qd)? + model.potential_energy(&q)?)
    };
    let mut y = state(&[0.3, -0.5, 0.02, 1.5, 2.0, -0.3]);
    let initial = energy(&y)?;
    let h = 2e-4;
    for step in 0..5000 {
        y = rk4_step(&mut derivative, step as f64 * h, &y, h)?;
    }
    let drift = (energy(&y)? - initial).abs();
    assert!(
        drift < 1e-9 * initial.abs().max(1.0),
        "energy drift {drift} J from {initial} J"
    );
    Ok(())
}

#[test]
fn a_supporting_force_at_the_centre_of_mass_cancels_gravity() -> TestResult {
    let (mass, length) = (3.0, 0.4);
    let model = Multibody::new(
        &[pendulum_link(None, Vector3::zeros(), mass, length)],
        gravity(),
    )?;
    let q = state(&[0.9]);
    let kinematics = model.kinematics(&q)?;
    let com = kinematics.point(0, &Vector3::new(0.0, -length, 0.0))?;
    let support = kinematics.force_on_link(0, &Vector3::new(0.0, mass * G, 0.0), &com)?;
    let tau = model.inverse_dynamics(&q, &state(&[0.0]), &state(&[0.0]), &[support])?;
    assert!(tau[0].abs() < 1e-12);
    Ok(())
}

#[test]
fn kinematics_places_a_hinged_point_on_its_circle() -> TestResult {
    let model = Multibody::new(
        &[pendulum_link(None, Vector3::new(1.0, 2.0, 3.0), 1.0, 0.5)],
        gravity(),
    )?;
    let tip = model
        .kinematics(&state(&[PI / 2.0]))?
        .point(0, &Vector3::new(0.0, -0.5, 0.0))?;
    assert!((tip - Vector3::new(1.5, 2.0, 3.0)).norm() < 1e-12);
    Ok(())
}

#[test]
fn invalid_models_and_states_are_rejected() {
    let mut bad_parent = pendulum_link(Some(3), Vector3::zeros(), 1.0, 0.1);
    bad_parent.name = "orphan".into();
    assert_eq!(
        Multibody::new(&[bad_parent], gravity()).err(),
        Some(MultibodyError::UnknownParent { link: 0, parent: 3 })
    );
    let mut bad_axis = pendulum_link(None, Vector3::zeros(), 1.0, 0.1);
    bad_axis.joint = Joint::Revolute {
        axis: Vector3::new(0.0, 0.0, 2.0),
    };
    assert_eq!(
        Multibody::new(&[bad_axis], gravity()).err(),
        Some(MultibodyError::AxisNotUnit { link: 0 })
    );
    let mut bad_mass = pendulum_link(None, Vector3::zeros(), -1.0, 0.1);
    bad_mass.name = "negative".into();
    assert_eq!(
        Multibody::new(&[bad_mass], gravity()).err(),
        Some(MultibodyError::InvalidMass { link: 0 })
    );
    let model = Multibody::new(
        &[pendulum_link(None, Vector3::zeros(), 1.0, 0.1)],
        gravity(),
    );
    let wrong = model.map(|m| m.mass_matrix(&state(&[0.0, 0.0])).err());
    assert_eq!(
        wrong,
        Ok(Some(MultibodyError::WrongLength {
            expected: 1,
            found: 2
        }))
    );
}
