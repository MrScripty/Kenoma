//! Labs of the chapters on multigrid and on fast methods: each chapter's
//! worked example read back through its lab, and each lab checked against
//! an independent result.

#![allow(clippy::indexing_slicing)]

use std::error::Error;

use biomech::tissue::direct::DirectSolver;
use biomech::tissue::solid::{Material, Solid};
use biomech::tissue::sparse::Held;
use biomech_labs::view::Frame;
use biomech_labs::{create, Lab};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

fn close(actual: f64, expected: f64, tolerance: f64) -> Result<(), String> {
    if (actual - expected).abs() <= tolerance {
        Ok(())
    } else {
        Err(format!(
            "expected {expected}, found {actual} (tolerance {tolerance})"
        ))
    }
}

/// Presses Step `times` times, as the viewer does: six frames to a press.
fn press(lab: &mut dyn Lab, times: usize) -> TestResult {
    let frame = lab.describe().frame_seconds;
    for _ in 0..6 * times {
        lab.advance(frame)?;
    }
    Ok(())
}

// ----------------------------------------------------------- solver race

const JACOBI: &str = "Iterations, corner-by-corner conjugate gradients";
const MULTIGRID: &str = "Iterations, multigrid conjugate gradients";
const MIXED: &str = "Iterations, MINRES with pressure as an unknown";
const RATE: &str = "Residual left by one multigrid cycle on its own";
const TIP: &str = "Sideways movement of the free end";

#[test]
fn solver_race_lab_reproduces_the_counts_in_the_chapter() -> TestResult {
    // The default block, 3 × 3 × 12 bricks. Iteration counts can move by a
    // few with the last digits of the arithmetic.
    let mut lab = create("solver-race")?;
    let frame = lab.frame();
    close(readout(&frame, "Unknowns solved for")?, 576.0, 0.0)?;
    close(readout(&frame, JACOBI)?, 49.0, 2.0)?;
    close(readout(&frame, MULTIGRID)?, 11.0, 1.0)?;
    close(readout(&frame, MIXED)?, 25.0, 2.0)?;
    close(readout(&frame, RATE)?, 0.388, 0.01)?;
    close(readout(&frame, TIP)?, 4.639, 0.001)?;
    // Nine presses: the bulk modulus is about 31 600 times the shear modulus.
    press(lab.as_mut(), 9)?;
    let frame = lab.frame();
    close(
        readout(&frame, "Bulk modulus ÷ shear modulus")?,
        10f64.powf(4.5),
        1e-6,
    )?;
    close(readout(&frame, JACOBI)?, 453.0, 10.0)?;
    close(readout(&frame, MULTIGRID)?, 198.0, 6.0)?;
    close(readout(&frame, MIXED)?, 31.0, 2.0)?;
    assert!(readout(&frame, RATE)? > 0.999);
    close(readout(&frame, TIP)?, 3.305, 0.001)?;
    assert!(frame.notice.starts_with("The bulk modulus has reached"));
    Ok(())
}

/// The lab's block, built again here: 24 × 24 × 96 mm, shear modulus
/// 5.23 kPa, bottom held, 5 mN sideways on the top face.
fn tip_by_factorisation(across: usize, ratio: f64) -> Result<f64, Box<dyn Error>> {
    let shear = 5230.0;
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::new(0.024, 0.024, 0.096),
        [across, across, 4 * across],
        Material {
            shear_modulus: shear,
            bulk_modulus: shear * ratio,
            fibre_law: None,
        },
        Vector3::z(),
    )?;
    let mut k = solid.stiffness_pattern();
    solid.assemble(solid.reference(), &[], Some(&mut k))?;
    let held: Vec<Held> = solid.reference().iter().map(|p| [p.z < 1e-12; 3]).collect();
    let top = solid
        .reference()
        .iter()
        .map(|p| p.z)
        .fold(f64::NEG_INFINITY, f64::max);
    let n = across;
    let node = |i: usize, j: usize, k: usize| i + (n + 1) * (j + (n + 1) * k);
    let mut loads = vec![Vector3::zeros(); solid.node_count()];
    for j in 0..n {
        for i in 0..n {
            for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let corner = node(i + di, j + dj, 4 * n);
                assert!((solid.reference()[corner].z - top).abs() < 1e-12);
                loads[corner].x += 0.005 / (4 * n * n) as f64;
            }
        }
    }
    let solution = DirectSolver::analyse(&k, &held)
        .and_then(|direct| direct.solve(&k, &loads))
        .ok_or("the factorisation failed")?;
    Ok(solution[node(n, n, 4 * n)].x)
}

#[test]
fn three_iterative_solvers_reach_the_factorisation_and_only_the_mixed_form_ignores_the_bulk_modulus(
) -> TestResult {
    for (mesh, across) in [(0.0, 2), (1.0, 3), (2.0, 4)] {
        let mut lab = create("solver-race")?;
        lab.set("mesh", mesh)?;
        let mut first = None;
        let mut mixed_at_1000 = 0.0;
        for sample in 0..=9 {
            let frame = lab.frame();
            let ratio = readout(&frame, "Bulk modulus ÷ shear modulus")?;
            close(ratio, 10f64.powf(f64::from(sample) / 2.0), 1e-9 * ratio)?;
            // The direct factorisation, an independent method, gives the same movement.
            let direct = 1e3 * tip_by_factorisation(across, ratio)?;
            close(readout(&frame, TIP)?, direct, 1e-6 * direct)?;
            close(
                readout(&frame, "Largest difference between the three answers")?,
                0.0,
                1e-3,
            )?;
            let counts = (
                readout(&frame, JACOBI)?,
                readout(&frame, MULTIGRID)?,
                readout(&frame, MIXED)?,
            );
            if sample == 0 {
                first = Some(counts);
                // Where squeezing is as easy as shearing, one cycle leaves
                // less than half the residual on every mesh.
                assert!(readout(&frame, RATE)? < 0.45);
            }
            if sample == 6 {
                mixed_at_1000 = counts.2;
            }
            if sample > 6 {
                // From 1000 times on, MINRES's count no longer rises.
                close(counts.2, mixed_at_1000, 3.0)?;
            }
            press(lab.as_mut(), 1)?;
        }
        let frame = lab.frame();
        let (jacobi, multigrid, _) = first.ok_or("no first sample")?;
        // The displacement-only solvers slow by several times; the cycle stalls.
        assert!(readout(&frame, JACOBI)? > 5.0 * jacobi);
        assert!(readout(&frame, MULTIGRID)? > 5.0 * multigrid);
        assert!(readout(&frame, RATE)? > 0.99);
    }
    Ok(())
}

// ------------------------------------------------------ iteration budget

const SWEEPS: &str = "End movement, Gauss–Seidel";
const GRADIENTS: &str = "End movement, conjugate gradients";
const TRUTH: &str = "End movement, solved to the end";

#[test]
fn iteration_budget_lab_reproduces_the_hand_worked_sweeps() -> TestResult {
    // Two springs, 100 and 10 000 N/m, pulled with 1 N. Each sweep moves the
    // end to (100/101) of where it was plus 0.1 mm, so after n sweeps it is
    // at 10.1 (1 − (100/101)ⁿ) mm; the balance is 10.1 mm.
    let mut lab = create("iteration-budget")?;
    let expected = |n: i32| 10.1 * (1.0 - (100.0f64 / 101.0).powi(n));
    let frame = lab.frame();
    close(readout(&frame, TRUTH)?, 10.1, 1e-9)?;
    close(readout(&frame, SWEEPS)?, 0.1, 1e-12)?;
    for (presses, sweeps) in [(1, 2), (2, 5), (3, 10), (5, 50), (8, 500)] {
        let mut lab = create("iteration-budget")?;
        press(lab.as_mut(), presses)?;
        let frame = lab.frame();
        close(
            readout(&frame, "Sweeps or iterations allowed")?,
            f64::from(sweeps),
            0.0,
        )?;
        close(readout(&frame, SWEEPS)?, expected(sweeps), 1e-9)?;
        // Conjugate gradients finish two unknowns in two iterations.
        close(readout(&frame, GRADIENTS)?, 10.1, 1e-9)?;
    }
    // Ten sweeps: 0.957 mm, so the pair seems 1045 N/m stiff instead of 99.
    press(lab.as_mut(), 3)?;
    let frame = lab.frame();
    close(readout(&frame, SWEEPS)?, 0.9566, 1e-4)?;
    close(
        readout(&frame, "Stiffness Gauss–Seidel's answer seems to have")?,
        1045.4,
        0.1,
    )?;
    close(readout(&frame, "Stiffness solved to the end")?, 99.01, 0.01)?;
    Ok(())
}

#[test]
fn a_fixed_budget_of_sweeps_leaves_more_undone_the_stiffer_the_stiff_part() -> TestResult {
    // On both models: Gauss–Seidel's share of the movement after a given
    // number of sweeps falls as the ratio rises, never exceeds the whole,
    // and rises with the sweeps; conjugate gradients have finished by the end.
    for model in [0.0, 1.0] {
        let mut shares = Vec::new();
        for ratio in [0.0, 1.0, 2.0] {
            let mut lab = create("iteration-budget")?;
            lab.set("model", model)?;
            lab.set("ratio", ratio)?;
            let mut previous = 0.0;
            for sample in 0..11 {
                let frame = lab.frame();
                let share = readout(&frame, "Gauss–Seidel's share of the movement")?;
                assert!(share >= previous - 1e-9 && share <= 100.0 + 1e-6);
                previous = share;
                // The seventh entry is a budget of 100 sweeps.
                if sample == 6 {
                    shares.push(share);
                }
                press(lab.as_mut(), 1)?;
            }
            let frame = lab.frame();
            let truth = readout(&frame, TRUTH)?;
            close(readout(&frame, GRADIENTS)?, truth, 1e-6 * truth)?;
        }
        assert!(
            shares.windows(2).all(|pair| pair[1] < pair[0]),
            "{shares:?}"
        );
    }
    Ok(())
}

#[test]
fn iteration_budget_lab_reproduces_the_steps_of_the_chapter() -> TestResult {
    let share = "Gauss–Seidel's share of the movement";
    // Two springs at a ratio of 10 000, 2000 sweeps: 1 − (10 000/10 001)²⁰⁰⁰.
    let mut lab = create("iteration-budget")?;
    lab.set("ratio", 2.0)?;
    press(lab.as_mut(), 10)?;
    let expected = 100.0 * (1.0 - (10_000.0f64 / 10_001.0).powi(2000));
    close(readout(&lab.frame(), share)?, expected, 1e-9)?;
    close(expected, 18.1, 0.05)?;
    // The block: at ratios 1, 100 and 10 000, 2000 sweeps reach about 67 %,
    // 13 % and 0.6 %; conjugate gradients have finished by 50, 200 and 500.
    for (ratio, last_share, finished_by) in [(0.0, 67.2, 5), (1.0, 12.8, 7), (2.0, 0.575, 8)] {
        let mut lab = create("iteration-budget")?;
        lab.set("model", 1.0)?;
        lab.set("ratio", ratio)?;
        press(lab.as_mut(), finished_by)?;
        let frame = lab.frame();
        let truth = readout(&frame, TRUTH)?;
        close(readout(&frame, GRADIENTS)?, truth, 1e-5 * truth)?;
        press(lab.as_mut(), 10 - finished_by)?;
        close(readout(&lab.frame(), share)?, last_share, 0.01 * last_share)?;
    }
    Ok(())
}

#[test]
fn solver_race_lab_reproduces_the_finest_block_of_the_chapter() -> TestResult {
    let mut lab = create("solver-race")?;
    lab.set("mesh", 3.0)?;
    let frame = lab.frame();
    close(readout(&frame, "Unknowns solved for")?, 2160.0, 0.0)?;
    close(readout(&frame, JACOBI)?, 83.0, 3.0)?;
    close(readout(&frame, MULTIGRID)?, 12.0, 1.0)?;
    close(readout(&frame, RATE)?, 0.40, 0.01)?;
    press(lab.as_mut(), 9)?;
    let frame = lab.frame();
    close(readout(&frame, JACOBI)?, 1298.0, 25.0)?;
    close(readout(&frame, MULTIGRID)?, 473.0, 10.0)?;
    close(readout(&frame, MIXED)?, 69.0, 3.0)?;
    Ok(())
}
