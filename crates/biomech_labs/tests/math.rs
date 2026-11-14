//! The mathematics-toolkit labs. Each lab is checked twice: its readouts must
//! reproduce the worked example of its chapter, and its results must agree
//! with a closed-form answer worked out here without the lab's own code.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;

use biomech_labs::view::{Frame, Item, Role};
use biomech_labs::{create, Lab};

type TestResult = Result<(), Box<dyn Error>>;

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

/// Checks one readout of the lab's current frame against an expected value.
fn expect(lab: &dyn Lab, label: &str, expected: f64, tolerance: f64) -> TestResult {
    let actual = readout(&lab.frame(), label)?;
    if (actual - expected).abs() > tolerance {
        return Err(format!("{label}: expected {expected}, read {actual}").into());
    }
    Ok(())
}

fn set_all(lab: &mut dyn Lab, values: &[(&str, f64)]) -> TestResult {
    for (name, value) in values {
        lab.set(name, *value)?;
    }
    Ok(())
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

// ---------------------------------------------------------------- vectors

#[test]
fn vector_sum_lab_reproduces_the_worked_example() -> TestResult {
    // Upper arm a = (0.1, −0.3, 0) m, forearm b = (0.3, 0, 0) m: the wrist is
    // at (0.4, −0.3, 0) m, 0.5 m from the shoulder, in direction (0.8, −0.6, 0).
    let mut lab = create("vector-sum")?;
    expect(lab.as_ref(), "a + b: x component", 0.4, 1e-12)?;
    expect(lab.as_ref(), "a + b: y component", -0.3, 1e-12)?;
    expect(lab.as_ref(), "a + b: z component", 0.0, 1e-12)?;
    expect(lab.as_ref(), "Length of a", 0.1_f64.sqrt(), 1e-12)?;
    expect(lab.as_ref(), "Length of b", 0.3, 1e-12)?;
    expect(lab.as_ref(), "Length of a + b", 0.5, 1e-12)?;
    expect(lab.as_ref(), "Direction of a + b: x", 0.8, 1e-12)?;
    expect(lab.as_ref(), "Direction of a + b: y", -0.6, 1e-12)?;
    // The marker follows a to the elbow, then b to the wrist.
    lab.advance(1.5)?;
    expect(
        lab.as_ref(),
        "Marker: distance from the shoulder",
        0.1_f64.sqrt(),
        1e-12,
    )?;
    lab.advance(1.5)?;
    expect(
        lab.as_ref(),
        "Marker: distance from the shoulder",
        0.5,
        1e-12,
    )?;
    Ok(())
}

#[test]
fn vector_sum_length_follows_the_law_of_cosines() -> TestResult {
    // |a + b|² = |a|² + |b|² + 2 a·b for any two arrows, in three dimensions.
    let cases = [
        ([0.2, -0.1, 0.2], [-0.1, 0.2, 0.2]), // square to each other: Pythagoras
        ([0.3, 0.0, 0.0], [-0.3, 0.0, 0.0]),  // opposite: the sum vanishes
        ([0.1, -0.3, 0.25], [0.3, 0.15, -0.2]),
    ];
    let mut lab = create("vector-sum")?;
    for (a, b) in cases {
        set_all(
            lab.as_mut(),
            &[
                ("ax", a[0]),
                ("ay", a[1]),
                ("az", a[2]),
                ("bx", b[0]),
                ("by", b[1]),
                ("bz", b[2]),
            ],
        )?;
        let expected = (dot(a, a) + dot(b, b) + 2.0 * dot(a, b)).max(0.0).sqrt();
        expect(lab.as_ref(), "Length of a + b", expected, 1e-12)?;
        let frame = lab.frame();
        let direction = [
            readout(&frame, "Direction of a + b: x")?,
            readout(&frame, "Direction of a + b: y")?,
            readout(&frame, "Direction of a + b: z")?,
        ];
        // A unit arrow has length one, except when the sum has no direction at all.
        let unit = if expected > 1e-9 { 1.0 } else { 0.0 };
        assert!((length(direction) - unit).abs() < 1e-12);
    }
    Ok(())
}

#[test]
fn dot_product_lab_reproduces_the_worked_example() -> TestResult {
    // F = (3, 4, 0) N and d = (4, 0, 0): F·d = 12, lengths 5 and 4,
    // cos θ = 12/20, and the part of F along d is 12/4 = 3 N.
    let mut lab = create("dot-product")?;
    expect(lab.as_ref(), "Dot product F · d", 12.0, 1e-12)?;
    expect(lab.as_ref(), "Length of F", 5.0, 1e-12)?;
    expect(lab.as_ref(), "Length of d", 4.0, 1e-12)?;
    expect(
        lab.as_ref(),
        "Angle between F and d",
        0.6_f64.acos().to_degrees(),
        1e-9,
    )?;
    expect(lab.as_ref(), "Part of F along d", 3.0, 1e-12)?;
    // The chapter's second case: d = (4, 3, 0) gives 24, and 24/5 = 4.8 N along d.
    lab.set("dy", 3.0)?;
    expect(lab.as_ref(), "Dot product F · d", 24.0, 1e-12)?;
    expect(lab.as_ref(), "Part of F along d", 4.8, 1e-12)?;
    // Stretching d changes the dot product but not the part of F along it.
    set_all(lab.as_mut(), &[("dx", 2.0), ("dy", 1.5)])?;
    expect(lab.as_ref(), "Dot product F · d", 12.0, 1e-12)?;
    expect(lab.as_ref(), "Part of F along d", 4.8, 1e-12)?;
    Ok(())
}

#[test]
fn dot_product_follows_the_cosine_of_the_angle() -> TestResult {
    // As d turns away from F at 30° per second, the part of F along d is
    // |F| cos(θ₀ + 30° t): zero when the arrows are square, −|F| when opposite.
    let mut lab = create("dot-product")?;
    let start = 0.6_f64.acos();
    let mut time = 0.0;
    for seconds in [0.4, 1.1, 2.5, 3.0, 4.0] {
        lab.advance(seconds)?;
        time += seconds;
        let angle = start + 30.0_f64.to_radians() * time;
        expect(lab.as_ref(), "Part of F along d", 5.0 * angle.cos(), 1e-9)?;
        expect(lab.as_ref(), "Dot product F · d", 20.0 * angle.cos(), 1e-9)?;
    }
    lab.reset();
    lab.advance((90.0 - start.to_degrees()) / 30.0)?;
    expect(lab.as_ref(), "Part of F along d", 0.0, 1e-9)?;
    expect(lab.as_ref(), "Angle between F and d", 90.0, 1e-9)?;
    // Square arrows that lie in no coordinate plane: (1, 2, 2)·(2, −2, 1) = 0.
    set_all(
        lab.as_mut(),
        &[
            ("fx", 1.0),
            ("fy", 2.0),
            ("fz", 2.0),
            ("dx", 2.0),
            ("dy", -2.0),
            ("dz", 1.0),
        ],
    )?;
    expect(lab.as_ref(), "Dot product F · d", 0.0, 1e-12)?;
    expect(lab.as_ref(), "Angle between F and d", 90.0, 1e-9)?;
    expect(lab.as_ref(), "Length of F", 3.0, 1e-12)?;
    Ok(())
}

fn cross_readouts(lab: &dyn Lab) -> Result<[f64; 3], String> {
    let frame = lab.frame();
    Ok([
        readout(&frame, "r × F: x component")?,
        readout(&frame, "r × F: y component")?,
        readout(&frame, "r × F: z component")?,
    ])
}

#[test]
fn cross_product_lab_reproduces_the_worked_example() -> TestResult {
    // r = (0.3, 0, 0) m and F = (0, −20, 0) N: r × F = (0, 0, −6) N·m.
    let mut lab = create("cross-product")?;
    assert_eq!(cross_readouts(lab.as_ref())?, [0.0, 0.0, -6.0]);
    expect(lab.as_ref(), "Length of r × F", 6.0, 1e-12)?;
    expect(lab.as_ref(), "Length of r", 0.3, 1e-12)?;
    expect(lab.as_ref(), "Length of F", 20.0, 1e-12)?;
    expect(lab.as_ref(), "Angle between r and F", 90.0, 1e-9)?;
    // A pull along the forearm adds nothing: F = (10, −20, 0) N gives the same arrow.
    lab.set("fx", 10.0)?;
    assert_eq!(cross_readouts(lab.as_ref())?, [0.0, 0.0, -6.0]);
    // Swapping the direction of the pull flips the arrow.
    set_all(lab.as_mut(), &[("fx", 0.0), ("fy", 20.0)])?;
    assert_eq!(cross_readouts(lab.as_ref())?, [0.0, 0.0, 6.0]);
    Ok(())
}

#[test]
fn cross_product_is_square_to_both_arrows_and_has_the_area_length() -> TestResult {
    let cases = [
        ([0.3, 0.0, 0.0], [10.0, -20.0, 0.0]),
        ([0.2, -0.1, 0.25], [6.0, 14.0, -8.0]),
        ([-0.3, 0.3, 0.1], [-20.0, 2.0, 12.0]),
    ];
    let mut lab = create("cross-product")?;
    for (r, f) in cases {
        set_all(
            lab.as_mut(),
            &[
                ("rx", r[0]),
                ("ry", r[1]),
                ("rz", r[2]),
                ("fx", f[0]),
                ("fy", f[1]),
                ("fz", f[2]),
            ],
        )?;
        let cross = cross_readouts(lab.as_ref())?;
        assert!(dot(cross, r).abs() < 1e-12, "not square to r");
        assert!(dot(cross, f).abs() < 1e-10, "not square to F");
        // Area of the parallelogram: |r|²|F|² − (r·F)² is the square of its area.
        let area = (dot(r, r) * dot(f, f) - dot(r, f).powi(2)).sqrt();
        expect(lab.as_ref(), "Length of r × F", area, 1e-10)?;
        // The same area from the angle: |r| |F| sin θ.
        let angle = readout(&lab.frame(), "Angle between r and F")?.to_radians();
        assert!((length(r) * length(f) * angle.sin() - area).abs() < 1e-10);
    }
    // As the pull turns at 30° per second the length follows |r| |F| |sin θ|.
    let mut lab = create("cross-product")?;
    for (seconds, angle) in [(1.0_f64, 120.0_f64), (2.0, 180.0), (3.0, 270.0)] {
        lab.advance(seconds)?;
        expect(
            lab.as_ref(),
            "Length of r × F",
            6.0 * angle.to_radians().sin().abs(),
            1e-9,
        )?;
    }
    Ok(())
}

// --------------------------------------------------------------- matrices

/// Volume enclosed by the moved block drawn in the scene, counted negative
/// when the block has been turned inside out.
fn drawn_volume(frame: &Frame) -> Result<f64, String> {
    frame
        .scene
        .iter()
        .find_map(|item| match item {
            Item::Mesh {
                vertices,
                triangles,
                role: Role::Reference,
            } => Some(
                triangles
                    .iter()
                    .map(|t| {
                        let [a, b, c] = t.map(|i| vertices[i as usize]);
                        let cross = [
                            b[1] * c[2] - b[2] * c[1],
                            b[2] * c[0] - b[0] * c[2],
                            b[0] * c[1] - b[1] * c[0],
                        ];
                        dot(a, cross) / 6.0
                    })
                    .sum(),
            ),
            _ => None,
        })
        .ok_or_else(|| "the scene has no moved block".to_string())
}

#[test]
fn matrix_transform_lab_reproduces_the_worked_example() -> TestResult {
    // Columns (2, 0, 0), (1, 1, 0), (0, 0, 1): the corner (1, 1, 1) goes to
    // (3, 1, 1) and the determinant is 2, so the unit cube becomes 2 m³.
    let mut lab = create("matrix-transform")?;
    expect(lab.as_ref(), "Determinant", 2.0, 1e-12)?;
    expect(lab.as_ref(), "Volume before", 1.0, 1e-12)?;
    expect(lab.as_ref(), "Volume after", 2.0, 1e-12)?;
    expect(lab.as_ref(), "Far corner goes to: x", 3.0, 1e-12)?;
    expect(lab.as_ref(), "Far corner goes to: y", 1.0, 1e-12)?;
    expect(lab.as_ref(), "Far corner goes to: z", 1.0, 1e-12)?;
    // Halving the third column restores the volume: longer and thinner.
    lab.set("m33", 0.5)?;
    expect(lab.as_ref(), "Determinant", 1.0, 1e-12)?;
    expect(lab.as_ref(), "Volume after", 1.0, 1e-12)?;
    Ok(())
}

#[test]
fn matrix_determinant_is_the_volume_of_the_drawn_block() -> TestResult {
    // (m11, m21, m12, m22, m33, shape), with the closed-form determinant
    // (m11·m22 − m12·m21)·m33 and the starting volume of each shape.
    let cases = [
        (2.0, 0.0, 1.0, 1.0, 1.0, 0.0),
        (0.8, 0.6, -0.6, 0.8, 1.0, 0.0), // a turn: volume unchanged
        (1.0, 0.0, 1.0, 1.0, 1.0, 1.0),  // a shear: volume unchanged
        (-1.0, 0.0, 0.0, 1.0, 1.0, 0.0), // a mirror: determinant −1
        (1.5, -0.4, 0.7, 1.2, 0.5, 1.0),
    ];
    let mut lab = create("matrix-transform")?;
    for (m11, m21, m12, m22, m33, shape) in cases {
        set_all(
            lab.as_mut(),
            &[
                ("shape", shape),
                ("m11", m11),
                ("m21", m21),
                ("m12", m12),
                ("m22", m22),
                ("m33", m33),
            ],
        )?;
        let determinant = (m11 * m22 - m12 * m21) * m33;
        let before = if shape == 0.0 { 1.0 } else { 0.09 };
        expect(lab.as_ref(), "Determinant", determinant, 1e-12)?;
        expect(lab.as_ref(), "Volume before", before, 1e-12)?;
        expect(
            lab.as_ref(),
            "Volume after",
            determinant.abs() * before,
            1e-12,
        )?;
        assert!((drawn_volume(&lab.frame())? - determinant * before).abs() < 1e-12);
    }
    // The turn with columns (0.8, 0.6, 0) and (−0.6, 0.8, 0) keeps the far
    // corner of the unit cube at its distance √3 from the origin.
    set_all(
        lab.as_mut(),
        &[
            ("shape", 0.0),
            ("m11", 0.8),
            ("m21", 0.6),
            ("m12", -0.6),
            ("m22", 0.8),
            ("m33", 1.0),
        ],
    )?;
    let frame = lab.frame();
    let corner = [
        readout(&frame, "Far corner goes to: x")?,
        readout(&frame, "Far corner goes to: y")?,
        readout(&frame, "Far corner goes to: z")?,
    ];
    assert!((length(corner) - 3.0_f64.sqrt()).abs() < 1e-12);
    Ok(())
}

#[test]
fn matrix_order_lab_reproduces_the_worked_example() -> TestResult {
    // A quarter turn and a stretch by 2 along x, applied to the point (1, 0, 0):
    // turn first gives (0, 1, 0); stretch first gives (0, 2, 0).
    let lab = create("matrix-order")?;
    expect(lab.as_ref(), "Turn first: far end x", 0.0, 1e-12)?;
    expect(lab.as_ref(), "Turn first: far end y", 1.0, 1e-12)?;
    expect(lab.as_ref(), "Stretch first: far end x", 0.0, 1e-12)?;
    expect(lab.as_ref(), "Stretch first: far end y", 2.0, 1e-12)?;
    expect(lab.as_ref(), "Gap between the far ends", 1.0, 1e-12)?;
    expect(lab.as_ref(), "Determinant, turn first", 2.0, 1e-12)?;
    expect(lab.as_ref(), "Determinant, stretch first", 2.0, 1e-12)?;
    Ok(())
}

#[test]
fn matrix_order_matches_the_closed_form_for_any_turn_and_stretch() -> TestResult {
    // Turning (1, 0) by α gives (cos α, sin α). Stretching x by k afterwards
    // gives (k cos α, sin α); stretching first gives (k cos α, k sin α). The
    // two far ends are therefore |k − 1| sin α apart, and agree when α = 0.
    let mut lab = create("matrix-order")?;
    for degrees in [0.0_f64, 30.0, 45.0, 90.0] {
        for factor in [0.5, 1.0, 1.7, 2.0] {
            set_all(lab.as_mut(), &[("angle", degrees), ("stretch", factor)])?;
            let (sin, cos) = degrees.to_radians().sin_cos();
            expect(lab.as_ref(), "Turn first: far end x", factor * cos, 1e-12)?;
            expect(lab.as_ref(), "Turn first: far end y", sin, 1e-12)?;
            expect(
                lab.as_ref(),
                "Stretch first: far end x",
                factor * cos,
                1e-12,
            )?;
            expect(
                lab.as_ref(),
                "Stretch first: far end y",
                factor * sin,
                1e-12,
            )?;
            expect(
                lab.as_ref(),
                "Gap between the far ends",
                (factor - 1.0).abs() * sin,
                1e-12,
            )?;
            // Either order changes volume by the same factor.
            expect(lab.as_ref(), "Determinant, turn first", factor, 1e-12)?;
            expect(lab.as_ref(), "Determinant, stretch first", factor, 1e-12)?;
        }
    }
    Ok(())
}

// ------------------------------------------------------------ derivatives

#[test]
fn slope_lab_reproduces_the_worked_example() -> TestResult {
    // x = t² at t = 1 s. Over a step of 1 s the rise is 3 m, so the estimate
    // is 3 m/s; the exact slope is 2 m/s. Steps of 0.1, 0.01 and 0.001 s give
    // 2.1, 2.01 and 2.001 m/s.
    let mut lab = create("slope")?;
    expect(lab.as_ref(), "Step h", 1.0, 0.0)?;
    expect(lab.as_ref(), "Rise over the step", 3.0, 1e-12)?;
    expect(lab.as_ref(), "Estimate: rise ÷ step", 3.0, 1e-12)?;
    expect(lab.as_ref(), "Exact slope", 2.0, 1e-12)?;
    expect(lab.as_ref(), "Estimate minus exact", 1.0, 1e-12)?;
    for (divisions, estimate) in [(1.0, 2.1), (2.0, 2.01), (3.0, 2.001)] {
        lab.set("divisions", divisions)?;
        expect(lab.as_ref(), "Estimate: rise ÷ step", estimate, 1e-9)?;
    }
    // Play divides the step by ten every second.
    lab.set("divisions", 0.0)?;
    lab.advance(2.0)?;
    expect(lab.as_ref(), "Step h", 0.01, 1e-15)?;
    expect(lab.as_ref(), "Estimate: rise ÷ step", 2.01, 1e-9)?;
    Ok(())
}

#[test]
fn slope_estimates_match_their_closed_forms_and_fail_for_tiny_steps() -> TestResult {
    let mut lab = create("slope")?;
    for t in [0.3_f64, 1.0] {
        for divisions in [0.0_f64, 0.5, 1.0, 2.0] {
            let h = 10.0_f64.powf(-divisions);
            // Rise over run worked out by algebra for each curve:
            //   t²:      ((t+h)² − t²)/h   = 2t + h
            //   ½t³:     ((t+h)³ − t³)/2h  = 1.5t² + 1.5th + 0.5h²
            //   2 sin t: 2(sin(t+h) − sin t)/h = 4 cos(t + h/2) sin(h/2)/h
            let closed = [
                (2.0 * t + h, 2.0 * t),
                (1.5 * t * t + 1.5 * t * h + 0.5 * h * h, 1.5 * t * t),
                (
                    4.0 * (t + 0.5 * h).cos() * (0.5 * h).sin() / h,
                    2.0 * t.cos(),
                ),
            ];
            for (curve, (estimate, exact)) in closed.into_iter().enumerate() {
                set_all(
                    lab.as_mut(),
                    &[
                        ("curve", curve as f64),
                        ("moment", t),
                        ("divisions", divisions),
                    ],
                )?;
                expect(lab.as_ref(), "Estimate: rise ÷ step", estimate, 1e-9)?;
                expect(lab.as_ref(), "Exact slope", exact, 1e-12)?;
            }
        }
    }
    // With 16 digits to work with, a step near 10⁻⁸ s is about the best: the
    // estimate is right to roughly eight digits. By 10⁻¹⁷ s the computer can
    // no longer tell 1 + h from 1, the rise is zero and so is the estimate.
    set_all(
        lab.as_mut(),
        &[("curve", 0.0), ("moment", 1.0), ("divisions", 8.0)],
    )?;
    assert!(readout(&lab.frame(), "Estimate minus exact")?.abs() < 1e-6);
    lab.set("divisions", 17.0)?;
    expect(lab.as_ref(), "Rise over the step", 0.0, 0.0)?;
    expect(lab.as_ref(), "Estimate: rise ÷ step", 0.0, 0.0)?;
    // The plotted distance from the exact slope is smallest in between.
    let frame = lab.frame();
    let plot = frame
        .plots
        .iter()
        .find(|plot| plot.name == "difference")
        .ok_or("no difference plot")?;
    let best = plot.series[0]
        .points
        .iter()
        .min_by(|a, b| a[1].total_cmp(&b[1]))
        .ok_or("empty plot")?;
    assert!(
        (6.0..=10.0).contains(&best[0]),
        "best step is 10^-{}",
        best[0]
    );
    Ok(())
}

#[test]
fn gradient_lab_reproduces_the_worked_example() -> TestResult {
    // height = x² + ½z² at (0.4, 0.6): height 0.34 m, slopes 2x = 0.8 and
    // z = 0.6, steepness √(0.64 + 0.36) = 1, uphill at atan(0.6/0.8) from x.
    let lab = create("gradient")?;
    expect(lab.as_ref(), "Height here", 0.34, 1e-12)?;
    expect(lab.as_ref(), "Slope along x", 0.8, 1e-12)?;
    expect(lab.as_ref(), "Slope along z", 0.6, 1e-12)?;
    expect(
        lab.as_ref(),
        "Steepness: length of the gradient",
        1.0,
        1e-12,
    )?;
    expect(
        lab.as_ref(),
        "Uphill direction, turning from x toward z",
        0.75_f64.atan().to_degrees(),
        1e-9,
    )?;
    Ok(())
}

#[test]
fn gradient_matches_measured_slopes_and_the_exact_downhill_path() -> TestResult {
    // The partial derivatives, measured the way the chapter defines them:
    // move the start a little along one axis and divide the change in
    // height by the distance moved. For this landscape the two-sided
    // estimate has no error.
    let mut lab = create("gradient")?;
    let height_at = |lab: &mut dyn Lab, x: f64, z: f64| -> Result<f64, Box<dyn Error>> {
        set_all(lab, &[("x", x), ("z", z)])?;
        Ok(readout(&lab.frame(), "Height here")?)
    };
    for (x, z) in [(0.4, 0.6), (-0.7, 0.2), (0.0, -0.9)] {
        let step = 0.05;
        let along_x = (height_at(lab.as_mut(), x + step, z)?
            - height_at(lab.as_mut(), x - step, z)?)
            / (2.0 * step);
        let along_z = (height_at(lab.as_mut(), x, z + step)?
            - height_at(lab.as_mut(), x, z - step)?)
            / (2.0 * step);
        set_all(lab.as_mut(), &[("x", x), ("z", z)])?;
        expect(lab.as_ref(), "Slope along x", along_x, 1e-12)?;
        expect(lab.as_ref(), "Slope along z", along_z, 1e-12)?;
        expect(
            lab.as_ref(),
            "Steepness: length of the gradient",
            along_x.hypot(along_z),
            1e-12,
        )?;
    }
    // Moving against the gradient at a quarter of a metre per second for each
    // unit of steepness gives dx/dt = −x/2 and dz/dt = −z/4, whose solutions
    // are x = x₀ e^(−t/2) and z = z₀ e^(−t/4).
    set_all(lab.as_mut(), &[("x", 0.4), ("z", 0.6)])?;
    let mut previous = readout(&lab.frame(), "Height here")?;
    for step in 1..=240 {
        lab.advance(1.0 / 60.0)?;
        let time = f64::from(step) / 60.0;
        let (x, z) = (0.4 * (-time / 2.0).exp(), 0.6 * (-time / 4.0).exp());
        expect(lab.as_ref(), "Height here", x * x + 0.5 * z * z, 1e-9)?;
        expect(lab.as_ref(), "Slope along x", 2.0 * x, 1e-9)?;
        expect(lab.as_ref(), "Slope along z", z, 1e-9)?;
        let height = readout(&lab.frame(), "Height here")?;
        assert!(height < previous, "the marker climbed at {time} s");
        previous = height;
    }
    Ok(())
}

// -------------------------------------------------------------- integrals

#[test]
fn adding_up_lab_reproduces_the_worked_example() -> TestResult {
    // v = 2t from 0 to 2 s in four pieces of 0.5 s, using the speed at the
    // start of each piece: (0 + 1 + 2 + 3) × 0.5 = 3 m. The exact distance is
    // the area of the triangle, ½ × 2 × 4 = 4 m.
    let mut lab = create("adding-up")?;
    expect(lab.as_ref(), "Width of each piece", 0.5, 1e-12)?;
    expect(lab.as_ref(), "Total of all the pieces", 3.0, 1e-12)?;
    expect(lab.as_ref(), "Exact distance", 4.0, 1e-12)?;
    expect(lab.as_ref(), "Total minus exact", -1.0, 1e-12)?;
    expect(lab.as_ref(), "Added so far", 0.0, 1e-12)?;
    // Advance a little, repeat: after two pieces 0 + 0.5 m, after all four 3 m.
    lab.advance(1.0)?;
    expect(lab.as_ref(), "Added so far", 0.5, 1e-12)?;
    lab.advance(1.0)?;
    expect(lab.as_ref(), "Added so far", 3.0, 1e-12)?;
    // Twice as many pieces halve the shortfall each time.
    for (pieces, total) in [(8.0, 3.5), (16.0, 3.75)] {
        lab.set("pieces", pieces)?;
        expect(lab.as_ref(), "Total of all the pieces", total, 1e-12)?;
    }
    // The chapter's second curve, v = 3t², with four pieces: 5.25 m from
    // rectangles and 8.25 m from trapezoids, against 8 m exactly.
    set_all(lab.as_mut(), &[("curve", 1.0), ("pieces", 4.0)])?;
    expect(lab.as_ref(), "Total of all the pieces", 5.25, 1e-12)?;
    expect(lab.as_ref(), "Exact distance", 8.0, 1e-12)?;
    lab.set("rule", 1.0)?;
    expect(lab.as_ref(), "Total of all the pieces", 8.25, 1e-12)?;
    Ok(())
}

#[test]
fn adding_up_totals_match_their_closed_forms() -> TestResult {
    // Sums worked out with the formulas for 0 + 1 + … + (n−1) and for
    // 0² + 1² + … + (n−1)², over the two seconds:
    //   v = 2t,  rectangles: 4(1 − 1/n)          trapezoids: 4 exactly
    //   v = 3t², rectangles: 4(n−1)(2n−1)/n²     trapezoids: 8 + 4/n²
    let mut lab = create("adding-up")?;
    for pieces in [1.0_f64, 2.0, 4.0, 7.0, 64.0] {
        let n = pieces;
        let closed = [
            (0.0, 0.0, 4.0 * (1.0 - 1.0 / n)),
            (0.0, 1.0, 4.0),
            (1.0, 0.0, 4.0 * (n - 1.0) * (2.0 * n - 1.0) / (n * n)),
            (1.0, 1.0, 8.0 + 4.0 / (n * n)),
        ];
        for (curve, rule, total) in closed {
            set_all(
                lab.as_mut(),
                &[("curve", curve), ("rule", rule), ("pieces", pieces)],
            )?;
            expect(lab.as_ref(), "Total of all the pieces", total, 1e-11)?;
            // Adding the pieces one after another arrives at the same total.
            lab.advance(2.0)?;
            expect(lab.as_ref(), "Added so far", total, 1e-11)?;
        }
    }
    Ok(())
}
