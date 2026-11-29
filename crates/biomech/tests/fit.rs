//! Least-squares fits of lines, circles, balls and polynomials: each must
//! recover an exact shape exactly, agree with a fit worked by hand, and
//! refuse points that do not determine the shape.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::f64::consts::PI;

use biomech::fit::{
    circle, circle_on_axis, line, polynomial, polynomial_value, root_mean_square, sphere, FitError,
};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn a_line_through_exact_points_is_recovered_and_a_hand_worked_fit_agrees() -> TestResult {
    let exact: Vec<[f64; 2]> = (0..7)
        .map(|i| [f64::from(i), 3.0 - 0.5 * f64::from(i)])
        .collect();
    let found = line(&exact)?;
    assert!((found.slope + 0.5).abs() < 1e-12 && (found.intercept - 3.0).abs() < 1e-12);

    // Three points worked by hand. n = 3, Σx = 3, Σx² = 5, Σy = 5, Σxy = 7:
    // slope = (3·7 − 3·5) / (3·5 − 3²) = 6/6 = 1,
    // intercept = (5 − 1·3) / 3 = 2/3.
    let found = line(&[[0.0, 1.0], [1.0, 1.0], [2.0, 3.0]])?;
    assert!((found.slope - 1.0).abs() < 1e-12);
    assert!((found.intercept - 2.0 / 3.0).abs() < 1e-12);
    // The misfits of a least-squares line add up to zero.
    let misfits: f64 = [[0.0, 1.0], [1.0, 1.0], [2.0, 3.0]]
        .iter()
        .map(|p| p[1] - (found.slope * p[0] + found.intercept))
        .sum();
    assert!(misfits.abs() < 1e-12);
    Ok(())
}

#[test]
fn a_circle_and_a_ball_through_exact_points_are_recovered() -> TestResult {
    let (centre, radius) = ([3.0, -2.0], 5.0);
    let on_circle: Vec<[f64; 2]> = (0..9)
        .map(|i| {
            let angle = 0.3 + 0.4 * f64::from(i);
            [
                centre[0] + radius * angle.cos(),
                centre[1] + radius * angle.sin(),
            ]
        })
        .collect();
    let found = circle(&on_circle)?;
    assert!((found.centre[0] - 3.0).abs() < 1e-10 && (found.centre[1] + 2.0).abs() < 1e-10);
    assert!((found.radius - 5.0).abs() < 1e-10);
    assert!(on_circle.iter().all(|p| found.misfit(p).abs() < 1e-10));
    // A point outside the circle has a positive misfit, one inside a negative one.
    assert!((found.misfit(&[3.0, 4.5]) - 1.5).abs() < 1e-10);
    assert!((found.misfit(&[3.0, 0.0]) + 3.0).abs() < 1e-10);

    let ball_centre = Vector3::new(0.01, -0.02, 0.03);
    let on_ball: Vec<Vector3<f64>> = (0..40)
        .map(|i| {
            let (polar, turn) = (0.2 + 0.03 * f64::from(i), 0.7 * f64::from(i));
            ball_centre
                + Vector3::new(
                    polar.sin() * turn.cos(),
                    polar.sin() * turn.sin(),
                    polar.cos(),
                ) * 0.011
        })
        .collect();
    let found = sphere(&on_ball)?;
    assert!((found.centre - ball_centre).norm() < 1e-12);
    assert!((found.radius - 0.011).abs() < 1e-12);
    assert!((found.misfit(&(ball_centre + Vector3::x() * 0.012)) - 0.001).abs() < 1e-12);
    Ok(())
}

#[test]
fn a_circle_centred_on_the_axis_agrees_with_the_fit_worked_by_hand() -> TestResult {
    // Three points [position along the axis, distance from it], in
    // millimetres: (−6, 8), (0, 10), (8, 6). Each gives one value of
    // y = s² + ρ²: 100, 100, 100. A horizontal line: slope 0, intercept 100,
    // so the centre is at s = 0 and R² = 100.
    let found = circle_on_axis(&[[-6.0, 8.0], [0.0, 10.0], [8.0, 6.0]])?;
    assert!(found.centre[0].abs() < 1e-12 && found.centre[1] == 0.0);
    assert!((found.radius - 10.0).abs() < 1e-12);

    // Moving the middle point outward by 0.5 mm: y = 100, 110.25, 100.
    // n = 3, Σs = 2, Σs² = 100, Σy = 310.25, Σsy = −600 + 0 + 800 = 200.
    // slope = (3·200 − 2·310.25) / (3·100 − 2²) = −20.5 / 296,
    // intercept = (310.25 − slope·2) / 3; centre = slope/2, R² = intercept + centre².
    let slope = -20.5 / 296.0;
    let intercept = (310.25 - 2.0 * slope) / 3.0;
    let centre = 0.5 * slope;
    let found = circle_on_axis(&[[-6.0, 8.0], [0.0, 10.5], [8.0, 6.0]])?;
    assert!((found.centre[0] - centre).abs() < 1e-12);
    assert!((found.radius - (intercept + centre * centre).sqrt()).abs() < 1e-12);

    // The general circle fit finds the same circle when the points are
    // mirrored in the axis, which puts its centre on the axis by symmetry.
    let mirrored = [
        [-6.0, 8.0],
        [0.0, 10.5],
        [8.0, 6.0],
        [-6.0, -8.0],
        [0.0, -10.5],
        [8.0, -6.0],
    ];
    let general = circle(&mirrored)?;
    assert!((general.centre[0] - found.centre[0]).abs() < 1e-10);
    assert!(general.centre[1].abs() < 1e-10);
    assert!((general.radius - found.radius).abs() < 1e-10);
    Ok(())
}

#[test]
fn scatter_on_a_short_arc_moves_the_fitted_radius_more_than_on_a_long_one() -> TestResult {
    // The same small waviness on the radius, sampled over a quarter of the
    // circle and over a twentieth of it.
    let wavy = |span: f64| -> Vec<[f64; 2]> {
        (0..40)
            .map(|i| {
                let fraction = f64::from(i) / 39.0;
                let angle = 0.5 * PI + span * (fraction - 0.5);
                let radius = 10.0 + 0.05 * (17.0 * fraction).sin();
                [radius * angle.cos(), radius * angle.sin()]
            })
            .collect()
    };
    let long = (circle(&wavy(0.5 * PI))?.radius - 10.0).abs();
    let short = (circle(&wavy(0.1 * PI))?.radius - 10.0).abs();
    assert!(long < 0.05, "quarter circle: radius off by {long}");
    assert!(short > 5.0 * long, "short arc {short} against {long}");
    Ok(())
}

#[test]
fn a_polynomial_is_recovered_and_its_misfit_falls_as_the_degree_rises() -> TestResult {
    let coefficients = [9.4, -4.1, 5.1, 4.5, -2.4];
    let samples: Vec<[f64; 2]> = (0..25)
        .map(|i| {
            let u = -1.0 + f64::from(i) / 12.0;
            [u, polynomial_value(&coefficients, u)]
        })
        .collect();
    let found = polynomial(&samples, 4)?;
    for (found, exact) in found.iter().zip(coefficients) {
        assert!((found - exact).abs() < 1e-9, "{found} against {exact}");
    }
    // Fitted with too low a degree, the misfit is larger the lower the degree.
    let misfit = |degree: usize| -> Result<f64, FitError> {
        let fitted = polynomial(&samples, degree)?;
        let errors: Vec<f64> = samples
            .iter()
            .map(|p| p[1] - polynomial_value(&fitted, p[0]))
            .collect();
        Ok(root_mean_square(&errors))
    };
    let by_degree = [misfit(0)?, misfit(1)?, misfit(2)?, misfit(3)?, misfit(4)?];
    assert!(by_degree.windows(2).all(|pair| pair[1] < pair[0]));
    assert!(by_degree[4] < 1e-9);
    // Horner's rule: 2 + 3x + 4x² at x = 2 is 24.
    assert_eq!(polynomial_value(&[2.0, 3.0, 4.0], 2.0), 24.0);
    assert_eq!(root_mean_square(&[3.0, -4.0, 0.0, 0.0]), 2.5);
    assert_eq!(root_mean_square(&[]), 0.0);
    Ok(())
}

#[test]
fn points_that_do_not_determine_a_shape_are_refused() {
    assert_eq!(
        line(&[[1.0, 2.0]]).err(),
        Some(FitError::TooFewPoints {
            needed: 2,
            found: 1
        })
    );
    // Two points with the same x fix no slope.
    assert_eq!(
        line(&[[1.0, 2.0], [1.0, 3.0]]).err(),
        Some(FitError::Degenerate)
    );
    // Points in a straight line lie on no circle.
    assert_eq!(
        circle(&[[0.0, 0.0], [1.0, 1.0], [2.0, 2.0], [3.0, 3.0]]).err(),
        Some(FitError::Degenerate)
    );
    assert_eq!(
        circle(&[[0.0, 0.0], [1.0, 0.0]]).err(),
        Some(FitError::TooFewPoints {
            needed: 3,
            found: 2
        })
    );
    // Points in one plane through the origin fix no ball.
    let flat: Vec<Vector3<f64>> = (0..6)
        .map(|i| Vector3::new(f64::from(i), f64::from(i * i), 0.0))
        .collect();
    assert_eq!(sphere(&flat).err(), Some(FitError::Degenerate));
    assert_eq!(
        polynomial(&[[0.0, 1.0], [1.0, 2.0]], 2).err(),
        Some(FitError::TooFewPoints {
            needed: 3,
            found: 2
        })
    );
}
