//! The labs of the sheets and tendons: a sleeve round a pressed body, a
//! thin sheet of bricks that locks, and a fibre-reinforced strip against a
//! rod's beam theory. Each is checked against its chapter's worked example
//! and against an answer worked out here without the lab's code.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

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

fn read(lab: &dyn Lab, label: &str) -> Result<f64, String> {
    readout(&lab.frame(), label)
}

fn expect(lab: &dyn Lab, label: &str, expected: f64, tolerance: f64) -> TestResult {
    let actual = read(lab, label)?;
    if (actual - expected).abs() > tolerance {
        return Err(format!("{label}: expected {expected}, read {actual}").into());
    }
    Ok(())
}

// ------------------------------------------------------------- sleeve ----

/// The worked example of "Sheets that only pull": 13 mmHg in a 40 mm
/// sleeve of 0.7 mm fascia with its fibres at ±37° to the arm's axis.
#[test]
fn the_pressed_sleeve_reproduces_the_worked_example() -> TestResult {
    let mut lab = create("pressed-sleeve")?;
    expect(lab.as_ref(), "Pressure inside the sleeve", 13.0, 1e-12)?;
    expect(lab.as_ref(), "Tension round the sleeve, T", 69.7, 0.05)?;
    expect(lab.as_ref(), "Radius of the sleeve", 40.25, 0.01)?;
    expect(lab.as_ref(), "Strain round the sleeve", 0.63, 0.01)?;
    expect(
        lab.as_ref(),
        "Thickness now, 0.7 mm × 1/(λ₁λ₂)",
        0.696,
        1e-3,
    )?;
    expect(lab.as_ref(), "T ÷ (p a)", 1.0, 1e-9)?;
    // Fibres round the arm: a tenth of a percent. Along it: 4.6 %.
    lab.set("fibres", 0.0)?;
    expect(lab.as_ref(), "Strain round the sleeve", 0.095, 0.002)?;
    lab.set("fibres", 2.0)?;
    expect(lab.as_ref(), "Strain round the sleeve", 4.61, 0.01)?;
    // Fibres along the arm and no matrix: nothing resists, no balance.
    lab.set("matrix", 1.0)?;
    let frame = lab.frame();
    assert!(
        frame.notice.contains("no defined shape"),
        "{}",
        frame.notice
    );
    // With no pressure no ring has a shape either.
    lab.set("matrix", 0.0)?;
    lab.set("fibres", 1.0)?;
    lab.set("pressure", 0.0)?;
    assert!(lab.frame().notice.contains("no defined shape"));
    Ok(())
}

/// Laplace's law, worked out here from the readouts alone: the tension is
/// the pressure times the distance to the middle of a side, and the sheet
/// thins as one over its stretch.
#[test]
fn the_pressed_sleeve_obeys_laplaces_law_and_keeps_its_volume() -> TestResult {
    let mut lab = create("pressed-sleeve")?;
    for (pressure, fibres) in [(5.0, 0.0), (13.0, 1.0), (30.0, 1.0), (20.0, 2.0)] {
        lab.set("pressure", pressure)?;
        lab.set("fibres", fibres)?;
        let frame = lab.frame();
        let p = 133.322 * pressure;
        let r = 1e-3 * readout(&frame, "Radius of the sleeve")?;
        let t = readout(&frame, "Tension round the sleeve, T")?;
        let laplace = p * r * (PI / 64.0).cos();
        assert!(
            (t - laplace).abs() < 1e-6 * laplace,
            "{t} against {laplace}"
        );
        let stretch = 1.0 + 0.01 * readout(&frame, "Strain round the sleeve")?;
        let thickness = readout(&frame, "Thickness now, 0.7 mm × 1/(λ₁λ₂)")?;
        assert!((thickness - 0.7 / stretch).abs() < 1e-12);
        // A regular polygon's radius grows with its sides' stretch.
        assert!((r - 0.04 * stretch).abs() < 1e-9);
    }
    Ok(())
}

// ---------------------------------------------------------- thin brick ----

/// The numbers of "Bending a sheet, and why thin bricks refuse to".
#[test]
fn the_thin_sheet_reproduces_the_worked_example() -> TestResult {
    let mut lab = create("thin-brick-locking")?;
    // Default: 2 mm thick on 8 mm bricks.
    expect(lab.as_ref(), "Brick length ÷ thickness", 4.0, 1e-12)?;
    expect(lab.as_ref(), "Bricks ÷ beam theory", 0.229, 0.005)?;
    lab.set("thickness", 1.0)?;
    expect(lab.as_ref(), "Bricks ÷ beam theory", 0.061, 0.003)?;
    expect(
        lab.as_ref(),
        "Deflection of the free end: bricks",
        0.18,
        0.01,
    )?;
    lab.set("thickness", 8.0)?;
    expect(lab.as_ref(), "Bricks ÷ beam theory", 1.70, 0.02)?;
    lab.set("along", 1.0)?;
    expect(lab.as_ref(), "Bricks ÷ beam theory", 2.48, 0.02)?;
    // Volume at every sample point: 2 to 5 % at every thickness.
    lab.set("along", 0.0)?;
    lab.set("brick", 1.0)?;
    for thickness in [1.0, 2.0, 4.0, 8.0] {
        lab.set("thickness", thickness)?;
        let ratio = read(lab.as_ref(), "Bricks ÷ beam theory")?;
        assert!((0.02..0.06).contains(&ratio), "{thickness} mm: {ratio}");
    }
    Ok(())
}

/// Beam theory worked out here, and the shear-locking law: the share of
/// beam theory depends on the brick's length over its thickness alone, and
/// falls about as its square for long thin bricks.
#[test]
fn the_thin_sheet_locks_as_its_bricks_grow_long() -> TestResult {
    let mut lab = create("thin-brick-locking")?;
    // Plane-strain beam theory for the full load: δ = F L³ / (3 E′ I).
    let (mu, kappa) = (4.0e5, 4.0e7);
    let young = 9.0 * kappa * mu / (3.0 * kappa + mu);
    let poisson = (3.0 * kappa - 2.0 * mu) / (2.0 * (3.0 * kappa + mu));
    let plane = young / (1.0 - poisson * poisson);
    for thickness in [1.0, 2.0, 4.0] {
        lab.set("thickness", thickness)?;
        let frame = lab.frame();
        let load = 1e-3 * readout(&frame, "Load on the free end")?;
        let inertia = 0.008 * (1e-3 * thickness).powi(3) / 12.0;
        let beam = load * 0.064_f64.powi(3) / (3.0 * plane * inertia);
        assert!((1e3 * beam - 3.0).abs() < 1e-9, "{thickness} mm: {beam}");
    }
    let share = |lab: &mut Box<dyn Lab>, thickness: f64, along: f64| -> Result<f64, String> {
        lab.set("thickness", thickness).map_err(|e| e.to_string())?;
        lab.set("along", along).map_err(|e| e.to_string())?;
        read(lab.as_ref(), "Bricks ÷ beam theory")
    };
    // The same aspect on two meshes gives the same share.
    let coarse = share(&mut lab, 4.0, 0.0)?;
    let fine = share(&mut lab, 2.0, 1.0)?;
    assert!(
        (coarse - fine).abs() < 0.01 * coarse,
        "{coarse} against {fine}"
    );
    // Doubling the aspect from 4 to 8 cuts the share by nearly four.
    let four = share(&mut lab, 2.0, 0.0)?;
    let eight = share(&mut lab, 1.0, 0.0)?;
    let factor = four / eight;
    assert!((3.4..4.0).contains(&factor), "{factor}");
    Ok(())
}

// ------------------------------------------------------- Saint-Venant ----

/// The numbers of "Rods: a line and a frame".
#[test]
fn the_tendon_slice_reproduces_the_worked_example() -> TestResult {
    let mut lab = create("saint-venant-tendon")?;
    expect(lab.as_ref(), "E/G", 64.0, 1e-12)?;
    expect(
        lab.as_ref(),
        "Largest difference from beam theory there ÷ mean stress",
        22.0,
        1.0,
    )?;
    expect(
        lab.as_ref(),
        "Distance to within 5 % of beam theory",
        15.0,
        1e-9,
    )?;
    lab.set("ratio", 3.0)?;
    expect(
        lab.as_ref(),
        "Distance to within 5 % of beam theory",
        27.0,
        1e-9,
    )?;
    expect(
        lab.as_ref(),
        "Largest difference from beam theory there ÷ mean stress",
        34.0,
        1.0,
    )?;
    lab.set("ratio", 0.0)?;
    expect(
        lab.as_ref(),
        "Distance to within 5 % of beam theory",
        11.0,
        1e-9,
    )?;
    Ok(())
}

/// Balance, worked out here: every section of the slice carries the whole
/// pull, and beam theory's line carries the same force as the bricks.
#[test]
fn every_section_of_the_tendon_slice_carries_the_pull() -> TestResult {
    let mut lab = create("saint-venant-tendon")?;
    for ratio in [0.0, 2.0, 3.0] {
        lab.set("ratio", ratio)?;
        for station in [1.0, 5.0, 21.0, 45.0] {
            lab.set("station", station)?;
            let frame = lab.frame();
            let pull = readout(&frame, "Pull on the attachment")?;
            let section = frame
                .plots
                .iter()
                .find(|p| p.name == "section")
                .ok_or("no section plot")?;
            // Each brick stands for 0.75 mm × 1 mm of the section; the plot
            // is in kPa and mm.
            let force = |series: usize| -> f64 {
                section.series[series]
                    .points
                    .iter()
                    .map(|p| 1e3 * p[1] * 0.75e-3 * 1e-3)
                    .sum()
            };
            let (bricks, beam) = (force(0), force(1));
            assert!(
                (bricks - pull).abs() < 0.02 * pull,
                "{ratio} {station}: {bricks} against {pull}"
            );
            assert!((beam - bricks).abs() < 1e-9 * pull);
        }
    }
    Ok(())
}
