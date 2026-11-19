//! The observed search for balance: the observer sees the start and every
//! accepted step, and watching changes nothing.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::f64::consts::PI;
use std::sync::Arc;

use biomech::joint::contact::{
    sphere_cap_patch, ArticularSurface, ContactPair, Foundation, FoundationLaw,
};
use biomech::joint::statics::{StaticIterate, StaticProblem, StaticSettings, StaticsError};
use biomech::joint::ForceElement;
use biomech::multibody::{Joint, LinkSpec, Multibody};
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// The skeleton, its force elements and the height of the ball at balance.
type Rig = (Multibody, Vec<Arc<dyn ForceElement>>, f64);

/// A 5 kg ball of radius 10 mm that slides along y above a flat layer of
/// cartilage 1.87 mm thick.
fn ball_on_layer() -> Result<Rig, Box<dyn Error>> {
    let (mass, gravity, radius, thickness) = (5.0, 9.80665, 0.010, 1.87e-3);
    let link = |name: &str, parent, joint, mass: f64| LinkSpec {
        name: name.into(),
        parent,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::identity() * (mass * 1e-4),
    };
    let skeleton = Multibody::new(
        &[
            link("base", None, Joint::Fixed, 0.0),
            link(
                "ball",
                Some(0),
                Joint::Prismatic { axis: Vector3::y() },
                mass,
            ),
        ],
        Vector3::new(0.0, -gravity, 0.0),
    )?;
    let foundation = Foundation {
        youngs_modulus: 0.7e6,
        poisson_ratio: 0.495,
        thickness,
        law: FoundationLaw::SmallStrain,
    };
    let pair: Arc<dyn ForceElement> = Arc::new(ContactPair {
        name: "ball on layer".into(),
        surface_link: 0,
        surface: ArticularSurface::Plane {
            point: Vector3::zeros(),
            normal: Vector3::y(),
        },
        patch_link: 1,
        points: sphere_cap_patch(&Vector3::zeros(), radius, &-Vector3::y(), 0.3, (300, 32)),
        foundation,
        damping: 0.0,
        damping_depth: 0.0,
        layers: None,
    });
    // π k R δ² = m g, with k the layer's stiffness per unit area and depth.
    let k = foundation.confined_modulus() / thickness;
    let depth = (mass * gravity / (PI * k * radius)).sqrt();
    Ok((skeleton, vec![pair], radius - depth))
}

#[test]
fn the_observer_sees_the_start_and_every_accepted_step() -> TestResult {
    let (skeleton, elements, balance) = ball_on_layer()?;
    let none = |_: &DVector<f64>| -> Result<DVector<f64>, StaticsError> { Ok(DVector::zeros(1)) };
    let problem = StaticProblem {
        skeleton: &skeleton,
        elements: &elements,
        free: &[0],
        step: &[1e-3],
        applied: &none,
    };
    // The ball starts 2 mm clear of the layer, where nothing resists it.
    let start = DVector::from_element(1, 0.012);
    let settings = StaticSettings::default();
    let mut seen: Vec<StaticIterate> = Vec::new();
    let found = problem.solve_observed(&start, settings, &mut |iterate| {
        seen.push(iterate.clone());
    })?;

    let first = seen.first().ok_or("nothing was observed")?;
    assert_eq!((first.iteration, first.rejected_trials), (0, 0));
    assert_eq!(first.q, start);
    // Clear of the layer the only force is the weight: 5 kg × g × 1 mm.
    assert!((first.imbalance - 5.0 * 9.80665 * 1e-3).abs() < 1e-12);
    for (index, iterate) in seen.iter().enumerate() {
        assert_eq!(iterate.iteration, index);
        assert!(iterate.added_stiffness > 0.0 && iterate.imbalance.is_finite());
    }
    let last = seen.last().ok_or("nothing was observed")?;
    assert_eq!(last.q, found.q);
    assert_eq!(last.iteration, found.iterations);
    assert!(last.imbalance <= settings.tolerance);
    // With no stiffness to begin with, the first steps follow the force and
    // may not be longer than two characteristic steps.
    let second = seen.get(1).ok_or("the solver took no step")?;
    assert!(second.q[0] < start[0] && start[0] - second.q[0] <= 2e-3 + 1e-12);
    // The search ends at the closed-form balance.
    assert!((found.q[0] - balance).abs() < 2e-3 * (0.010 - balance));
    Ok(())
}

#[test]
fn watching_the_search_does_not_change_it() -> TestResult {
    let (skeleton, elements, _) = ball_on_layer()?;
    let none = |_: &DVector<f64>| -> Result<DVector<f64>, StaticsError> { Ok(DVector::zeros(1)) };
    let problem = StaticProblem {
        skeleton: &skeleton,
        elements: &elements,
        free: &[0],
        step: &[1e-3],
        applied: &none,
    };
    let start = DVector::from_element(1, 0.0105);
    let plain = problem.solve(&start, StaticSettings::default())?;
    let mut count = 0;
    let observed = problem.solve_observed(&start, StaticSettings::default(), &mut |_| {
        count += 1;
    })?;
    assert_eq!(plain.q, observed.q);
    assert_eq!(plain.net_force, observed.net_force);
    assert_eq!(plain.iterations, observed.iterations);
    assert_eq!(count, plain.iterations + 1);

    // A search that is not allowed enough steps reports that it did not
    // finish, having shown the observer the steps it did take.
    let mut seen = 0;
    let short = problem.solve_observed(
        &start,
        StaticSettings {
            tolerance: 1e-9,
            max_iterations: 1,
        },
        &mut |_| seen += 1,
    );
    assert!(matches!(short, Err(StaticsError::NotConverged { .. })));
    assert_eq!(seen, 2);
    Ok(())
}
