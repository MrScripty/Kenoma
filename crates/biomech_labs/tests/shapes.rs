//! The labs of the part "Shapes from numbers". Each is checked twice: its
//! readouts reproduce the worked example of its chapter, and its results
//! agree with an answer worked out here independently (a closed form, a
//! count, or an earlier computation on the same atlas surfaces).

use std::error::Error;
use std::f64::consts::PI;

use biomech_labs::view::Frame;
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

// ------------------------------------------------------------ section-fit --

/// "A muscle from a few numbers": r = 12 + 3 cos 2θ mm has area
/// π 12² + (π/2) 3² = 466.53 mm² and, over 120 mm, 55.98 cm³; a circle
/// (K = 0) gives 452.39 mm², 54.29 cm³ and an error of 3 |cos 2θ| mm,
/// 3/√2 = 2.12 mm root mean square.
#[test]
fn section_fit_reproduces_the_worked_example() -> TestResult {
    let mut lab = create("section-fit")?;
    let exact = PI * 144.0 + 0.5 * PI * 9.0;
    expect(
        lab.as_ref(),
        "Fitted section at the middle of the length: area",
        exact,
        1e-3,
    )?;
    expect(
        lab.as_ref(),
        "Exact area of the test body's section",
        exact,
        1e-9,
    )?;
    expect(lab.as_ref(), "Root mean square error", 0.0, 1e-6)?;
    expect(
        lab.as_ref(),
        "Cavalieri's sum of the fitted sections",
        exact * 0.12,
        1e-3,
    )?;
    expect(lab.as_ref(), "Numbers that fix the fitted shape", 70.0, 0.0)?;
    lab.set("harmonics", 0.0)?;
    expect(
        lab.as_ref(),
        "Fitted section at the middle of the length: area",
        PI * 144.0,
        1e-3,
    )?;
    expect(
        lab.as_ref(),
        "Root mean square error",
        3.0 / 2.0_f64.sqrt(),
        1e-3,
    )?;
    expect(lab.as_ref(), "Largest error", 3.0, 1e-3)?;
    expect(
        lab.as_ref(),
        "Cavalieri's sum of the fitted sections",
        PI * 144.0 * 0.12,
        1e-3,
    )?;
    Ok(())
}

/// Cavalieri's sum of the atlas sections agrees with the volume inside the
/// surface; brachialis has as many sections that are not star-shaped as an
/// independent computation on the raw atlas surface found (27 of 45, R12d);
/// and six harmonics with sixteen control values bring the long head of the
/// biceps within the 0.47 mm that computation found, to a tenth of a
/// millimetre.
#[test]
fn section_fit_agrees_with_the_atlas_and_an_earlier_fit() -> TestResult {
    let mut lab = create("section-fit")?;
    set_all(
        lab.as_mut(),
        &[("body", 1.0), ("harmonics", 6.0), ("controls", 16.0)],
    )?;
    let frame = lab.frame();
    let inside = readout(&frame, "Volume inside the surface")?;
    let sum = readout(&frame, "Cavalieri's sum of the surface's sections")?;
    assert!((sum / inside - 1.0).abs() < 1e-3, "{sum} against {inside}");
    let rms = readout(&frame, "Root mean square error")?;
    assert!((rms - 0.47).abs() < 0.1, "{rms}");
    lab.set("body", 3.0)?;
    expect(lab.as_ref(), "Sections", 45.0, 0.0)?;
    expect(
        lab.as_ref(),
        "Sections not star-shaped about their centre",
        27.0,
        0.0,
    )?;
    assert!(!lab.frame().notice.is_empty());
    Ok(())
}

// --------------------------------------------------------- fibre-template --

/// "Coordinates that live in the muscle": at the middle of the spindle's
/// belly the Jacobian is diag(120, 30, 20) mm, so a template at 45° in the
/// cube becomes atan(30 tan 45° / 120) = 14.04° in the muscle.
#[test]
fn fibre_template_reproduces_the_worked_example() -> TestResult {
    let lab = create("fibre-template")?;
    let expected = (30.0_f64 / 120.0).atan().to_degrees();
    expect(
        lab.as_ref(),
        "Template fibre's angle to the line at u = ½, v = ¾, w = ½",
        expected,
        1e-3,
    )?;
    Ok(())
}

/// A parallel template and an end-to-end potential agree on the shapes
/// whose fibres run along them; every map keeps a positive Jacobian.
#[test]
fn parallel_templates_agree_with_the_potential() -> TestResult {
    let mut lab = create("fibre-template")?;
    for body in 0..3 {
        set_all(
            lab.as_mut(),
            &[
                ("body", f64::from(body)),
                ("template", 0.0),
                ("potential", 0.0),
            ],
        )?;
        let frame = lab.frame();
        let median = readout(
            &frame,
            "Angle between template and potential fibres: median",
        )?;
        assert!(median < 1.0, "body {body}: {median}°");
        assert!(readout(&frame, "Smallest Jacobian determinant of the map, sampled")? > 0.0);
        assert!(frame.notice.is_empty());
    }
    Ok(())
}

// ---------------------------------------------------------- muscle-o-grid --

/// "Meshes that follow the muscle": an O-grid with 8 cells round (a square
/// of 2 × 2) and 2 layers out has 2² + 4 · 2 · 2 = 20 bricks a layer, and
/// 700 over 35 layers.
#[test]
fn o_grid_reproduces_the_worked_example() -> TestResult {
    let lab = create("muscle-o-grid")?;
    expect(lab.as_ref(), "Bricks in each layer", 20.0, 0.0)?;
    expect(lab.as_ref(), "Bricks", 700.0, 0.0)?;
    Ok(())
}

/// On the test body every O-grid brick is certified, and every brick of the
/// polar grid's innermost layer has a corner with a zero Jacobian. The
/// bricks of an O-grid fill exactly the prism on the polygon through its
/// outline points: those points lie in the directions of points spaced
/// evenly along the edges of the middle square, at the radius
/// 12 + 3 cos 2θ mm, and the polygon's area times the 120 mm length is the
/// bricks' volume.
#[test]
fn o_grid_counts_and_volume_agree_with_hand_answers() -> TestResult {
    let mut lab = create("muscle-o-grid")?;
    set_all(lab.as_mut(), &[("body", 1.0), ("grid", 0.0)])?;
    let bricks = readout(&lab.frame(), "Bricks")?;
    expect(
        lab.as_ref(),
        "Bricks certified by their Bernstein coefficients",
        bricks,
        0.0,
    )?;
    expect(
        lab.as_ref(),
        "Bricks with a corner where the Jacobian is zero or less",
        0.0,
        0.0,
    )?;
    lab.set("grid", 1.0)?;
    expect(
        lab.as_ref(),
        "Bricks with a corner where the Jacobian is zero or less",
        8.0 * 35.0,
        0.0,
    )?;
    set_all(
        lab.as_mut(),
        &[("grid", 0.0), ("around", 32.0), ("outward", 4.0)],
    )?;
    // Directions of 8 evenly spaced points along each side of a square.
    let per_side = 8;
    let mut points = Vec::new();
    for k in 0..4 * per_side {
        let (side, step) = (k / per_side, k % per_side);
        let t = -1.0 + 2.0 * step as f64 / per_side as f64;
        let (y, z) = match side {
            0 => (1.0, t),
            1 => (-t, 1.0),
            2 => (-1.0, -t),
            _ => (t, -1.0),
        };
        let theta = f64::atan2(z, y);
        let r = 12.0 + 3.0 * (2.0 * theta).cos();
        points.push((r * theta.cos(), r * theta.sin()));
    }
    let mut twice = 0.0;
    for (i, (y0, z0)) in points.iter().enumerate() {
        let (y1, z1) = points
            .get((i + 1) % points.len())
            .copied()
            .unwrap_or_default();
        twice += y0 * z1 - y1 * z0;
    }
    let polygon_volume = 0.5 * twice * 120.0 / 1000.0; // mm³ → cm³
    expect(
        lab.as_ref(),
        "Volume of the bricks",
        polygon_volume,
        1e-9 * polygon_volume,
    )?;
    Ok(())
}
