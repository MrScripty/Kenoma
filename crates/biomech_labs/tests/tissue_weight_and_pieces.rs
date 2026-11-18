//! The laboratories of "Tissue that has weight" and of the section "Two
//! pieces in one brick": each chapter's worked example read back through
//! its lab, and each lab checked against an independent result (a closed
//! form, a balance of forces, or a count made by hand).

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;

use biomech_labs::{create, Lab};

type TestResult = Result<(), Box<dyn Error>>;

fn read(lab: &dyn Lab, label: &str) -> Result<f64, String> {
    lab.frame()
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

fn expect(lab: &dyn Lab, label: &str, expected: f64, tolerance: f64) -> TestResult {
    let actual = read(lab, label)?;
    if (actual - expected).abs() > tolerance {
        return Err(format!("{label}: expected {expected}, read {actual}").into());
    }
    Ok(())
}

const DENSITY: f64 = 1060.0;
const GRAVITY: f64 = 9.81;

// ------------------------------------------------------------ sag-and-jiggle

#[test]
fn sag_lab_reproduces_the_hanging_column_of_the_worked_example() -> TestResult {
    let lab = create("sag-and-jiggle")?;
    // 10 × 10 × 100 mm of muscle tissue at 50 kPa.
    let weight = DENSITY * GRAVITY * 0.01 * 0.01 * 0.1;
    expect(lab.as_ref(), "Weight of the tissue", weight, 1e-12)?;
    // ρ g L² / (2 × 3μ), worked out here.
    let theory = DENSITY * GRAVITY * 0.1 * 0.1 / (2.0 * 3.0 * 50.0e3);
    expect(
        lab.as_ref(),
        "Linear theory for the column, ρ g L² ÷ (2 × 3μ)",
        1000.0 * theory,
        1e-9,
    )?;
    // The chapter's 0.340 mm, 2 % short of the theory's 0.347 mm.
    expect(lab.as_ref(), "Drop", 0.340, 0.0005)?;
    let drop = read(lab.as_ref(), "Drop")?;
    assert!(drop < 1000.0 * theory && drop > 0.97 * 1000.0 * theory);
    Ok(())
}

#[test]
fn sag_lab_supports_carry_the_whole_weight_and_small_drops_scale_as_one_over_shear() -> TestResult {
    let mut lab = create("sag-and-jiggle")?;
    for body in [0.0, 1.0] {
        lab.set("body", body)?;
        lab.set("shear", 50.0)?;
        // A balance of forces: whatever the shape, the glued ends carry the
        // whole weight.
        let weight = read(lab.as_ref(), "Weight of the tissue")?;
        expect(
            lab.as_ref(),
            "Carried by the glued ends",
            weight,
            1e-6 * weight,
        )?;
        let stiff = read(lab.as_ref(), "Drop")?;
        lab.set("shear", 25.0)?;
        let half = read(lab.as_ref(), "Drop")?;
        // In the linear range half the stiffness gives twice the drop.
        assert!((half / stiff - 2.0).abs() < 0.02, "{half} against {stiff}");
        lab.set("gravity", 0.0)?;
        expect(lab.as_ref(), "Drop", 0.0, 1e-12)?;
        expect(lab.as_ref(), "Carried by the glued ends", 0.0, 1e-9)?;
        lab.set("gravity", 1.0)?;
    }
    Ok(())
}

#[test]
fn sag_lab_reproduces_the_chapters_steps() -> TestResult {
    let mut lab = create("sag-and-jiggle")?;
    for (shear, drop) in [(25.0, 0.683), (5.0, 3.54), (2.5, 7.39), (0.5, 51.0)] {
        lab.set("shear", shear)?;
        expect(lab.as_ref(), "Drop", drop, 0.006 * drop)?;
    }
    lab.set("body", 1.0)?;
    for (shear, drop) in [(50.0, 0.495), (25.0, 0.987), (5.0, 4.67), (0.5, 23.7)] {
        lab.set("shear", shear)?;
        expect(lab.as_ref(), "Drop", drop, 0.006 * drop)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- split-brick

#[test]
fn split_brick_lab_counts_the_worked_example() -> TestResult {
    let mut lab = create("split-brick")?;
    // Counted by hand in the chapter: 3 × 10 × 3 bricks, 4 × 11 × 4 nodes;
    // the middle column above the base, 8 layers × 3 deep, holds two
    // pieces; two planes of 8 × 4 new corners.
    expect(lab.as_ref(), "Bricks that hold tissue", 90.0, 0.0)?;
    expect(
        lab.as_ref(),
        "Bricks whose tissue is in two pieces",
        0.0,
        0.0,
    )?;
    expect(lab.as_ref(), "Nodes", 176.0, 0.0)?;
    lab.set("copies", 1.0)?;
    expect(lab.as_ref(), "Bricks that hold tissue", 90.0, 0.0)?;
    expect(
        lab.as_ref(),
        "Bricks whose tissue is in two pieces",
        24.0,
        0.0,
    )?;
    expect(
        lab.as_ref(),
        "Bricks solved for, copies included",
        114.0,
        0.0,
    )?;
    expect(lab.as_ref(), "Nodes", 176.0 + 2.0 * 8.0 * 4.0, 0.0)?;
    Ok(())
}

#[test]
fn split_brick_lab_glues_the_prongs_only_without_copies() -> TestResult {
    let mut lab = create("split-brick")?;
    // The chapter's steps: 4 mm of pull.
    expect(lab.as_ref(), "Left prong's top moved", 3.89, 0.01)?;
    expect(lab.as_ref(), "Width of the slot at the top", 4.01, 0.01)?;
    lab.set("copies", 1.0)?;
    expect(lab.as_ref(), "Left prong's top moved", 0.12, 0.01)?;
    expect(lab.as_ref(), "Width of the slot at the top", 7.72, 0.01)?;
    // Independent of the numbers: with no pull nothing moves, and the slot
    // keeps its 4 mm.
    lab.set("pull", 0.0)?;
    expect(lab.as_ref(), "Left prong's top moved", 0.0, 1e-9)?;
    expect(lab.as_ref(), "Width of the slot at the top", 4.0, 1e-9)?;
    Ok(())
}
