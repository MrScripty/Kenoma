//! The laboratory of "Steps near a saddle": the chapter's steps read back
//! through it, and its results checked against independent facts: the
//! three cures that reach a balance from the same start reach the same one,
//! the exact stiffness is positive definite there, and the column stops
//! being able to stay straight where Euler's formula for a column glued at
//! both ends says it should.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;

use biomech_labs::view::Frame;
use biomech_labs::{create, Lab};

type TestResult = Result<(), Box<dyn Error>>;

const NO_REPAIR: f64 = 0.0;
const REPAIRED: f64 = 1.0;
const SHIFTED: f64 = 2.0;
const MASS: f64 = 3.0;

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

/// Runs the chosen method to the end and returns the final frame.
fn run(lab: &mut dyn Lab, method: f64) -> Result<Frame, Box<dyn Error>> {
    lab.set("method", method)?;
    let frame = lab.describe().frame_seconds;
    // 200 presses at most, six frames each.
    for _ in 0..6 * 200 {
        lab.advance(frame)?;
    }
    Ok(lab.frame())
}

/// The largest unbalanced force after each step of the current search.
fn residuals(frame: &Frame, method: &str) -> Result<Vec<f64>, String> {
    frame
        .plots
        .iter()
        .find(|p| p.name == "residual")
        .and_then(|p| p.series.iter().find(|s| s.label == method))
        .map(|s| s.points.iter().map(|p| 10f64.powf(p[1])).collect())
        .ok_or_else(|| format!("no series {method}"))
}

#[test]
fn newton_shift_lab_reproduces_the_chapters_steps_at_a_quarter_squeeze() -> TestResult {
    let mut lab = create("newton-shift")?;
    let repaired = run(lab.as_mut(), REPAIRED)?;
    assert_eq!(readout(&repaired, "Steps taken")?, 65.0);
    let bow = readout(&repaired, "Bow at the middle")?;
    assert!((bow.abs() - 9.99).abs() < 0.01, "bow {bow} mm");

    let shifted = run(lab.as_mut(), SHIFTED)?;
    assert_eq!(readout(&shifted, "Steps taken")?, 31.0);
    let tail = residuals(&shifted, "Shifted stiffness")?;
    let last: Vec<f64> = tail.iter().rev().take(3).rev().copied().collect();
    // The chapter's 7.0e-4, 1.6e-6 and 1.8e-9 N: the doubling of digits.
    for (value, expected) in last.iter().zip([7.0e-4, 1.6e-6, 1.8e-9]) {
        assert!(
            (value / expected - 1.0).abs() < 0.05,
            "{value} against {expected}"
        );
    }

    let plain = run(lab.as_mut(), NO_REPAIR)?;
    assert_eq!(readout(&plain, "Steps taken")?, 5.0);
    assert!(readout(&plain, "Bow at the middle")?.abs() < 1e-5);
    assert_eq!(readout(&plain, "Straight balance is stable")?, 0.0);
    assert!(plain.notice.contains("saddle"));

    let mass = run(lab.as_mut(), MASS)?;
    assert_eq!(readout(&mass, "Steps taken")?, 110.0);
    Ok(())
}

#[test]
fn newton_shift_lab_cures_reach_one_stable_balance() -> TestResult {
    let mut lab = create("newton-shift")?;
    let mut bows = Vec::new();
    for method in [REPAIRED, SHIFTED, MASS] {
        let frame = run(lab.as_mut(), method)?;
        assert!(readout(&frame, "Largest unbalanced force")? <= 1e-7);
        // Where the search ended the exact stiffness factorises: a minimum.
        assert_eq!(
            readout(
                &frame,
                "Exact stiffness positive definite where the last step began"
            )?,
            1.0
        );
        bows.push(readout(&frame, "Bow at the middle")?);
    }
    for bow in &bows {
        assert!((bow - bows[0]).abs() < 1e-3, "{bows:?}");
    }
    Ok(())
}

#[test]
fn newton_shift_lab_at_fifteen_percent_finds_the_straight_column_at_each_cures_pace() -> TestResult
{
    let mut lab = create("newton-shift")?;
    lab.set("squeeze", 15.0)?;
    assert_eq!(readout(&lab.frame(), "Straight balance is stable")?, 1.0);
    for (method, steps) in [
        (NO_REPAIR, 4.0),
        (SHIFTED, 4.0),
        (REPAIRED, 23.0),
        (MASS, 77.0),
    ] {
        let frame = run(lab.as_mut(), method)?;
        assert_eq!(readout(&frame, "Steps taken")?, steps, "method {method}");
        assert!(readout(&frame, "Bow at the middle")?.abs() < 1e-3);
    }
    Ok(())
}

#[test]
fn newton_shift_lab_column_bows_where_eulers_formula_says() -> TestResult {
    // Euler's load for a column glued at both ends, 4π² E I / L², is a
    // strain of 4π² (b²/12) / L² for a square side b and length L: with
    // b = 12 mm and L = 48 mm, 20.6 %. The straight column must be stable
    // at 20 % and not at 21 %.
    let euler = 4.0 * std::f64::consts::PI.powi(2) * (0.012_f64.powi(2) / 12.0) / 0.048_f64.powi(2);
    assert!(euler > 0.20 && euler < 0.21);
    let mut lab = create("newton-shift")?;
    lab.set("squeeze", 20.0)?;
    assert_eq!(readout(&lab.frame(), "Straight balance is stable")?, 1.0);
    lab.set("squeeze", 21.0)?;
    assert_eq!(readout(&lab.frame(), "Straight balance is stable")?, 0.0);
    let frame = run(lab.as_mut(), SHIFTED)?;
    assert_eq!(readout(&frame, "Steps taken")?, 33.0);
    assert!((readout(&frame, "Bow at the middle")?.abs() - 3.63).abs() < 0.01);
    Ok(())
}
