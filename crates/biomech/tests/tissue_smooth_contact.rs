//! The smooth distance used for deep contact: its derivatives, its
//! continuity where the trilinear distance has jumps, and how far it lies
//! from the true distance.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::tissue::contact::{interpolant, smooth_interpolant};
use nalgebra::{Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

const RADIUS: f64 = 0.02;
const SPACING: f64 = 0.002;

/// Signed distance to a ball of radius 20 mm on a 2 mm grid.
fn ball() -> Result<SignedDistanceGrid, Box<dyn Error>> {
    Ok(SignedDistanceGrid::build(
        &tissue_shapes::sphere(RADIUS, 48, 96)?,
        &SdfSettings {
            spacing: SPACING,
            padding: 0.008,
            narrow_band: None,
        },
    )?)
}

/// Points near the ball's surface that fall on no particular place of the grid.
fn probes() -> Vec<Vector3<f64>> {
    (0..40)
        .map(|index| {
            let k = f64::from(index);
            let direction = Vector3::new(
                (0.7 * k + 0.3).sin(),
                (1.3 * k + 1.1).cos(),
                (0.4 * k - 0.6).sin(),
            )
            .normalize();
            direction * (RADIUS + 0.0031 * (0.9 * k).sin())
        })
        .collect()
}

#[test]
fn the_smooth_distance_has_the_derivatives_it_reports() -> TestResult {
    // Gradient against central differences of the value, and second
    // derivative against central differences of the gradient.
    let grid = ball()?;
    let step = 1e-6;
    for point in probes() {
        let (_, gradient, hessian) = smooth_interpolant(&grid, &point).ok_or("outside")?;
        let mut numeric_hessian = Matrix3::zeros();
        for axis in 0..3 {
            let mut shift = Vector3::zeros();
            shift[axis] = step;
            let (above, above_gradient, _) =
                smooth_interpolant(&grid, &(point + shift)).ok_or("outside")?;
            let (below, below_gradient, _) =
                smooth_interpolant(&grid, &(point - shift)).ok_or("outside")?;
            let slope = (above - below) / (2.0 * step);
            assert!(
                (slope - gradient[axis]).abs() < 1e-7,
                "at {point:?}: slope {slope} against {}",
                gradient[axis]
            );
            numeric_hessian.set_column(axis, &((above_gradient - below_gradient) / (2.0 * step)));
        }
        // The second derivative jumps at the faces of the boxes around the
        // nodes; a difference that straddles one is skipped.
        let inside_one_box = (0..3).all(|axis| {
            let along = (point[axis] - grid.origin()[axis]) / SPACING;
            ((along - along.round()).abs() - 0.5).abs() > 2.0 * step / SPACING
        });
        if inside_one_box {
            assert!(
                (numeric_hessian - hessian).amax() < 1e-4 * hessian.amax().max(1.0),
                "at {point:?}: {numeric_hessian} against {hessian}"
            );
        }
        assert!((hessian - hessian.transpose()).amax() < 1e-9 * hessian.amax().max(1.0));
    }
    Ok(())
}

#[test]
fn the_smooth_distance_has_no_jump_in_slope_where_the_trilinear_one_has() -> TestResult {
    // Just either side of a face between two grid cells, along the face's
    // normal: the trilinear slope along that normal jumps, the smooth one
    // does not. The face is taken where the ball's surface curves across it.
    let grid = ball()?;
    let origin = grid.origin();
    // A node plane x = constant that cuts the ball's surface obliquely.
    let plane = origin.x + SPACING * ((0.012 - origin.x) / SPACING).round();
    let height = (RADIUS * RADIUS - plane * plane).sqrt();
    let (mut worst_trilinear, mut worst_smooth) = (0.0_f64, 0.0_f64);
    for index in 0..20 {
        let turn = 0.3 * f64::from(index);
        let on_face = Vector3::new(
            plane,
            height * turn.cos() + 0.0003,
            height * turn.sin() + 0.0007,
        );
        let offset = Vector3::new(1e-9, 0.0, 0.0);
        let jump = |sample: &dyn Fn(&Vector3<f64>) -> Option<Vector3<f64>>| -> Option<f64> {
            Some(
                (sample(&(on_face + offset))? - sample(&(on_face - offset))?)
                    .x
                    .abs(),
            )
        };
        let trilinear = jump(&|p| interpolant(&grid, p).map(|found| found.1)).ok_or("outside")?;
        let smooth =
            jump(&|p| smooth_interpolant(&grid, p).map(|found| found.1)).ok_or("outside")?;
        worst_trilinear = worst_trilinear.max(trilinear);
        worst_smooth = worst_smooth.max(smooth);
    }
    assert!(
        worst_trilinear > 0.01,
        "the trilinear slope jumps by {worst_trilinear}"
    );
    assert!(
        worst_smooth < 1e-6,
        "the smooth slope jumps by {worst_smooth}"
    );
    println!("largest jump in slope across a cell face: trilinear {worst_trilinear:.3}, smooth {worst_smooth:.1e}");
    Ok(())
}

#[test]
fn the_smooth_distance_is_exact_for_a_plane_and_close_for_a_ball() -> TestResult {
    let grid = ball()?;
    // Near the ball's surface it lies outside the true distance by about
    // h²/(8R)·3 at most (the surface is rounded off in three directions at
    // once where it is oblique to the grid): under a hundredth of the
    // spacing here, with unit slope to within 1 %.
    let mut worst = 0.0_f64;
    for point in probes() {
        let (value, gradient, _) = smooth_interpolant(&grid, &point).ok_or("outside")?;
        let exact = point.norm() - RADIUS;
        worst = worst.max((value - exact).abs());
        assert!(
            (gradient.norm() - 1.0).abs() < 0.01,
            "slope {}",
            gradient.norm()
        );
        assert!(gradient.dot(&point.normalize()) > 0.99);
    }
    assert!(
        worst < 3.0 * SPACING * SPACING / (8.0 * RADIUS) + 2e-5,
        "smooth distance off by {worst} m"
    );
    // Next to the middle of a flat face it is the distance itself.
    let slab = SignedDistanceGrid::build(
        &tissue_shapes::box_surface(
            Vector3::new(-0.03, -0.03, -0.03),
            Vector3::new(0.06, 0.06, 0.03),
            [6, 6, 3],
        )?,
        &SdfSettings {
            spacing: SPACING,
            padding: 0.008,
            narrow_band: None,
        },
    )?;
    for height in [-0.0031, -0.0007, 0.0013, 0.0042] {
        let point = Vector3::new(0.0013, -0.0021, height);
        let (value, gradient, hessian) = smooth_interpolant(&slab, &point).ok_or("outside")?;
        assert!((value - height).abs() < 1e-12, "{value} at height {height}");
        assert!((gradient - Vector3::z()).amax() < 1e-9);
        assert!(hessian.amax() < 1e-6);
    }
    // Outside the grid, and within half a cell of its edge, there is none.
    assert!(smooth_interpolant(&grid, &Vector3::new(1.0, 0.0, 0.0)).is_none());
    let edge = grid.origin() + Vector3::repeat(0.4 * SPACING);
    assert!(smooth_interpolant(&grid, &edge).is_none());
    assert!(smooth_interpolant(&grid, &Vector3::new(f64::NAN, 0.0, 0.0)).is_none());
    println!(
        "smooth distance within {:.4} mm of the ball's true distance",
        worst * 1e3
    );
    Ok(())
}
