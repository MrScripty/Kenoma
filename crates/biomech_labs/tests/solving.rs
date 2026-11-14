//! Labs of the part on solving: each chapter's worked example read back
//! through its lab, and each lab checked against an independent result.

use std::error::Error;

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

/// The points of the series named `label` in one plot.
fn curve(frame: &Frame, plot: &str, label: &str) -> Result<Vec<[f64; 2]>, String> {
    frame
        .plots
        .iter()
        .find(|p| p.name == plot)
        .and_then(|p| p.series.iter().find(|s| s.label == label))
        .map(|s| s.points.clone())
        .ok_or_else(|| format!("plot {plot} has no series named {label}"))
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

// ---------------------------------------------------------- stiff decay

/// Index of each rule in the lab's choice control.
const EXPLICIT: f64 = 0.0;
const BACKWARD: f64 = 1.0;
const TR_BDF2: f64 = 2.0;
/// Rate of the decay in the lab, per second.
const RATE: f64 = 100.0;

/// The amplification factor of TR-BDF2 on y′ = −k y, written out from the
/// chapter's formula: (1 − (√2 − 1) hk) ÷ (1 + (1 − √½) hk)².
fn tr_bdf2_factor(hk: f64) -> f64 {
    let root = std::f64::consts::SQRT_2;
    (1.0 - (root - 1.0) * hk) / (1.0 + (1.0 - 0.5 * root) * hk).powi(2)
}

#[test]
fn stiff_decay_lab_reproduces_the_hand_worked_steps() -> TestResult {
    // k = 100 per second and a step of 25 ms: h k = 2.5, past explicit Euler's
    // limit of 2. Explicit Euler multiplies by 1 − 2.5 = −1.5 at every step.
    let mut lab = create("stiff-decay")?;
    let frame = lab.frame();
    close(readout(&frame, "Step × rate, h k")?, 2.5, 1e-12)?;
    close(
        readout(&frame, "One step multiplies the value by")?,
        -1.5,
        1e-12,
    )?;
    close(
        readout(&frame, "Explicit Euler's step limit, 2 ÷ k")?,
        20.0,
        1e-12,
    )?;
    for expected in [-1.5, 2.25, -3.375] {
        press(lab.as_mut(), 1)?;
        close(readout(&lab.frame(), "Computed value")?, expected, 1e-12)?;
    }
    close(lab.frame().time, 0.075, 1e-12)?;
    // Backward Euler multiplies by 1 ÷ (1 + 2.5) = 0.2857.
    lab.set("rule", BACKWARD)?;
    close(
        readout(&lab.frame(), "One step multiplies the value by")?,
        0.2857,
        5e-5,
    )?;
    for expected in [0.2857, 0.0816, 0.0233] {
        press(lab.as_mut(), 1)?;
        close(readout(&lab.frame(), "Computed value")?, expected, 5e-5)?;
    }
    // The exact value after three steps is e^(−7.5) = 0.00055.
    close(
        readout(&lab.frame(), "Exact value")?,
        (-7.5_f64).exp(),
        1e-12,
    )?;
    // TR-BDF2 multiplies by (1 − 1.0355) ÷ 1.7322² = −0.0118.
    lab.set("rule", TR_BDF2)?;
    close(
        readout(&lab.frame(), "One step multiplies the value by")?,
        -0.0118,
        5e-5,
    )?;
    press(lab.as_mut(), 1)?;
    close(readout(&lab.frame(), "Computed value")?, -0.0118, 5e-5)?;
    Ok(())
}

#[test]
fn stiff_decay_rules_follow_their_closed_forms_and_only_explicit_euler_can_grow() -> TestResult {
    type Factor = fn(f64) -> f64;
    let rules: [(f64, Factor); 3] = [
        (EXPLICIT, |hk| 1.0 - hk),
        (BACKWARD, |hk| 1.0 / (1.0 + hk)),
        (TR_BDF2, tr_bdf2_factor),
    ];
    for step_ms in [1.0, 5.0, 19.0, 25.0, 60.0, 200.0] {
        let hk = step_ms * 1e-3 * RATE;
        for (rule, factor) in rules {
            let mut lab = create("stiff-decay")?;
            lab.set("rule", rule)?;
            lab.set("step", step_ms)?;
            // After n steps the value is the factor to the power n, and the
            // exact value is e^(−k t).
            let mut expected = 1.0;
            for _ in 0..6 {
                if !lab.frame().notice.is_empty() {
                    break;
                }
                press(lab.as_mut(), 1)?;
                expected *= factor(hk);
                let frame = lab.frame();
                let value = readout(&frame, "Computed value")?;
                close(value, expected, 1e-9 * expected.abs().max(1e-3))?;
                close(
                    readout(&frame, "Exact value")?,
                    (-RATE * frame.time).exp(),
                    1e-12,
                )?;
                if rule != EXPLICIT {
                    assert!(value.abs() < 1.0, "an implicit rule grew: {value}");
                }
            }
        }
    }
    // Below its limit explicit Euler decays for the whole run; above it the
    // lab stops the run and says why.
    let run = |step_ms: f64| -> Result<Frame, Box<dyn Error>> {
        let mut lab = create("stiff-decay")?;
        lab.set("step", step_ms)?;
        press(lab.as_mut(), 60)?;
        Ok(lab.frame())
    };
    let inside = run(19.0)?;
    assert!(readout(&inside, "Computed value")?.abs() < 0.02);
    assert!(inside.notice.starts_with("The run ends"));
    let outside = run(25.0)?;
    assert!(readout(&outside, "Computed value")?.abs() > 100.0);
    assert!(outside.notice.starts_with("Stopped"));
    // The plotted curves are the same closed forms.
    for (name, factor) in [
        ("Explicit Euler", rules[0].1),
        ("Backward Euler", rules[1].1),
        ("TR-BDF2", rules[2].1),
    ] {
        let points = curve(&outside, "amplification", name)?;
        assert!(points.len() > 20, "{name} has {} points", points.len());
        for [hk, value] in points {
            close(value, factor(hk), 1e-12)?;
        }
    }
    Ok(())
}

// --------------------------------------------------------- stiff tendon

/// Index of each tendon strain and tolerance in the lab's choice controls.
const STRAIN_4_9: f64 = 1.0;
const STRAIN_2: f64 = 2.0;
const STRAIN_0_2: f64 = 5.0;
const TIGHT: f64 = 1.0;

struct Lift {
    explicit_steps: f64,
    implicit_steps: f64,
    explicit_evaluations: f64,
    implicit_evaluations: f64,
    angle: f64,
    difference: f64,
}

fn lift(strain: f64, tolerance: f64) -> Result<Lift, Box<dyn Error>> {
    let mut lab = create("stiff-tendon")?;
    lab.set("strain", strain)?;
    lab.set("tolerance", tolerance)?;
    lab.advance(1.0)?;
    let frame = lab.frame();
    assert!(frame.notice.starts_with("The run ends"), "{}", frame.notice);
    // By the end every step has been taken.
    close(
        readout(&frame, "Explicit rule: steps so far")?,
        readout(&frame, "Explicit rule: steps for the whole second")?,
        0.0,
    )?;
    Ok(Lift {
        explicit_steps: readout(&frame, "Explicit rule: steps for the whole second")?,
        implicit_steps: readout(&frame, "Implicit rule: steps for the whole second")?,
        explicit_evaluations: readout(&frame, "Explicit rule: evaluations of the equations")?,
        implicit_evaluations: readout(&frame, "Implicit rule: evaluations of the equations")?,
        angle: readout(&frame, "Elbow angle")?,
        difference: readout(&frame, "Angle at 1 s: implicit minus explicit")?,
    })
}

#[test]
fn stiff_tendon_lab_reproduces_the_counts_in_the_chapter() -> TestResult {
    // The chapter's table. Counts of steps depend on the last digits of the
    // arithmetic, so each is allowed to differ by a twentieth.
    let near = |found: f64, quoted: f64| close(found, quoted, 0.05 * quoted);
    let own = lift(STRAIN_4_9, 0.0)?;
    near(own.explicit_steps, 37.0)?;
    near(own.implicit_steps, 42.0)?;
    near(own.explicit_evaluations, 260.0)?;
    near(own.implicit_evaluations, 625.0)?;
    close(own.angle, 114.9, 0.1)?;
    let stiff = lift(STRAIN_0_2, 0.0)?;
    near(stiff.explicit_steps, 722.0)?;
    near(stiff.implicit_steps, 40.0)?;
    near(stiff.explicit_evaluations, 4395.0)?;
    near(stiff.implicit_evaluations, 593.0)?;
    // The lab opens on the arm at rest at 20° with no step taken.
    let lab = create("stiff-tendon")?;
    let frame = lab.frame();
    close(readout(&frame, "Elbow angle")?, 20.0, 1e-9)?;
    close(readout(&frame, "Explicit rule: steps so far")?, 0.0, 0.0)?;
    close(readout(&frame, "Implicit rule: steps so far")?, 0.0, 0.0)?;
    Ok(())
}

#[test]
fn the_two_rules_agree_and_only_the_explicit_one_pays_for_a_stiffer_tendon() -> TestResult {
    // Two rules built on different mathematics, each controlling its own
    // error, must land on the same motion to within what they were allowed.
    let mut explicit_before = 0.0;
    for (index, strain) in (STRAIN_2 as usize..=STRAIN_0_2 as usize).enumerate() {
        let loose = lift(strain as f64, 0.0)?;
        let tight = lift(strain as f64, TIGHT)?;
        assert!(loose.difference.abs() < 0.1, "{}°", loose.difference);
        assert!(tight.difference.abs() < 0.01, "{}°", tight.difference);
        close(loose.angle, tight.angle, 0.01)?;
        // Each halving of the tendon's stretch (2 %, 1 %, 0.5 %) nearly doubles
        // the explicit rule's steps; the last step, to 0.2 %, is a factor 2.5.
        if index > 0 {
            let growth = loose.explicit_steps / explicit_before;
            assert!(growth > 1.7, "explicit steps grew only {growth}-fold");
        }
        explicit_before = loose.explicit_steps;
        // The implicit rule's steps are set by accuracy alone: the same for
        // every tendon, and about four times as many for a hundredth of the error.
        assert!((35.0..=50.0).contains(&loose.implicit_steps));
        let ratio = tight.implicit_steps / loose.implicit_steps;
        assert!(
            (3.5..=5.0).contains(&ratio),
            "implicit steps grew {ratio}-fold"
        );
    }
    // With the stiffest tendon the explicit rule is held by stability: asking
    // for a hundredth of the error costs it almost nothing more.
    let (loose, tight) = (lift(STRAIN_0_2, 0.0)?, lift(STRAIN_0_2, TIGHT)?);
    assert!(tight.explicit_steps < 1.05 * loose.explicit_steps);
    assert!(loose.explicit_steps > 15.0 * loose.implicit_steps);
    Ok(())
}

// -------------------------------------------------------- descent paths

#[test]
fn descent_paths_lab_reproduces_the_hand_worked_steps() -> TestResult {
    // 5x + 4y = 1.8 and 4x + 5y = 0, whose solution is (1, −0.8).
    let mut lab = create("descent-paths")?;
    let position = |frame: &Frame, method: &str| -> Result<[f64; 2], String> {
        Ok([
            readout(frame, &format!("{method}: x"))?,
            readout(frame, &format!("{method}: y"))?,
        ])
    };
    let at = |found: [f64; 2], x: f64, y: f64| -> Result<(), String> {
        close(found[0], x, 1e-12)?;
        close(found[1], y, 1e-12)
    };
    // Step 1, shared by both methods: a fifth of the residual (1.8, 0).
    press(lab.as_mut(), 1)?;
    let frame = lab.frame();
    at(position(&frame, "Steepest descent")?, 0.36, 0.0)?;
    at(position(&frame, "Conjugate gradients")?, 0.36, 0.0)?;
    close(
        readout(&frame, "Steepest descent: residual left")?,
        0.8,
        1e-12,
    )?;
    // Step 2: steepest descent moves a fifth of (0, −1.44); conjugate gradients arrive.
    press(lab.as_mut(), 1)?;
    let frame = lab.frame();
    at(position(&frame, "Steepest descent")?, 0.36, -0.288)?;
    at(position(&frame, "Conjugate gradients")?, 1.0, -0.8)?;
    close(
        readout(&frame, "Steepest descent: residual left")?,
        0.64,
        1e-12,
    )?;
    close(
        readout(&frame, "Conjugate gradients: residual left")?,
        0.0,
        0.0,
    )?;
    // Step 3 of steepest descent: 0.36 + 0.2 × 1.152 = 0.5904.
    press(lab.as_mut(), 1)?;
    at(position(&lab.frame(), "Steepest descent")?, 0.5904, -0.288)?;
    close(
        readout(
            &lab.frame(),
            "Steepest descent: steps to shrink the residual a millionfold",
        )?,
        62.0,
        0.0,
    )?;
    Ok(())
}

#[test]
fn steepest_descent_needs_the_steps_its_formula_gives_and_conjugate_gradients_two() -> TestResult {
    let mut lab = create("descent-paths")?;
    for narrowness in (1..=100).map(f64::from) {
        lab.set("narrowness", narrowness)?;
        press(lab.as_mut(), 12)?;
        let frame = lab.frame();
        // From the worst start every step leaves (κ − 1)/(κ + 1) of the
        // residual, so n steps leave that to the power n (Shewchuk 1994,
        // equation 27), and a millionth is reached at the first whole n with
        // ((κ − 1)/(κ + 1))ⁿ ≤ 10⁻⁶.
        let factor = (narrowness - 1.0) / (narrowness + 1.0);
        let mut needed = 1.0;
        while factor.powf(needed) > 1e-6 {
            needed += 1.0;
        }
        close(
            readout(
                &frame,
                "Steepest descent: steps to shrink the residual a millionfold",
            )?,
            needed,
            0.0,
        )?;
        for [step, left] in curve(&frame, "residual", "steepest descent")? {
            close(left, factor.powf(step), 1e-9)?;
        }
        // Two unknowns: conjugate gradients need two steps, or one in a round bowl.
        close(
            readout(
                &frame,
                "Conjugate gradients: steps to shrink it a millionfold",
            )?,
            if narrowness == 1.0 { 1.0 } else { 2.0 },
            0.0,
        )?;
        // Both end at the solution of the two equations: x = 1, y = −(κ − 1)/(κ + 1).
        close(readout(&frame, "Conjugate gradients: x")?, 1.0, 1e-9)?;
        close(readout(&frame, "Conjugate gradients: y")?, -factor, 1e-9)?;
    }
    // The measured points of the last plot lie on its formula.
    let frame = lab.frame();
    let formula = curve(&frame, "steps-needed", "formula for steepest descent")?;
    let measured = curve(&frame, "steps-needed", "steepest descent")?;
    assert!(measured.len() > 10);
    for [narrowness, steps] in measured {
        let expected = formula
            .iter()
            .find(|point| point[0] == narrowness)
            .ok_or("the formula is not plotted at a measured narrowness")?;
        close(steps, expected[1], 0.0)?;
    }
    Ok(())
}

// ---------------------------------------------------- tissue iterations

/// The lab's block: 2 cm square, 4 cm long, shear modulus 3 kPa, pulled with 0.1 N.
const SIDE: f64 = 0.02;
const LENGTH: f64 = 0.04;
const SHEAR: f64 = 3.0e3;
const PULL: f64 = 0.1;

#[test]
fn tissue_iterations_lab_reproduces_the_counts_in_the_chapter() -> TestResult {
    let mut lab = create("tissue-iterations")?;
    let frame = lab.frame();
    close(readout(&frame, "Bulk modulus ÷ shear modulus")?, 1.0, 1e-12)?;
    close(readout(&frame, "Unknowns solved for")?, 264.0, 0.0)?;
    // Iteration counts can move by one or two with the last digits of the arithmetic.
    close(readout(&frame, "Conjugate-gradient iterations")?, 33.0, 2.0)?;
    close(readout(&frame, "Stretch of the block")?, 1.4815, 5e-5)?;
    // Four presses: the bulk modulus is 100 times the shear modulus.
    press(lab.as_mut(), 4)?;
    let frame = lab.frame();
    close(
        readout(&frame, "Bulk modulus ÷ shear modulus")?,
        100.0,
        1e-9,
    )?;
    close(
        readout(&frame, "Conjugate-gradient iterations")?,
        108.0,
        5.0,
    )?;
    // Ten presses: 100 000 times, where the run ends.
    press(lab.as_mut(), 8)?;
    let frame = lab.frame();
    close(readout(&frame, "Bulk modulus ÷ shear modulus")?, 1e5, 1e-6)?;
    close(
        readout(&frame, "Conjugate-gradient iterations")?,
        257.0,
        13.0,
    )?;
    close(readout(&frame, "Stretch of the block")?, 1.1111, 5e-5)?;
    close(
        readout(&frame, "Stretch if its volume could not change")?,
        1.1111,
        5e-5,
    )?;
    assert!(frame.notice.starts_with("The bulk modulus has reached"));
    Ok(())
}

#[test]
fn the_block_stretches_as_small_strain_elasticity_says_while_iterations_climb() -> TestResult {
    // The system the lab solves is the tissue's response to a small pull,
    // which is linear elasticity with shear modulus μ and bulk modulus κ:
    // the mean stress is κ times the volume strain, and each stress less the
    // mean is 2μ times the matching strain less a third of the volume strain.
    // For a pull σ along one axis with free sides, the mean stress is σ/3, so
    //   volume strain = σ / (3κ),
    // and the axial equation σ − σ/3 = 2μ (e − volume strain / 3) gives
    //   e = σ/(3μ) + σ/(9κ) = σ (3κ + μ) / (9κμ).
    let stress = PULL / (SIDE * SIDE);
    for mesh in 0..3 {
        let mut lab = create("tissue-iterations")?;
        lab.set("mesh", f64::from(mesh))?;
        let mut previous = 0.0;
        let mut first = 0.0;
        for sample in 0..=10 {
            let frame = lab.frame();
            let ratio = readout(&frame, "Bulk modulus ÷ shear modulus")?;
            close(ratio, 10f64.powf(f64::from(sample) / 2.0), 1e-9 * ratio)?;
            let bulk = SHEAR * ratio;
            let strain = stress * (3.0 * bulk + SHEAR) / (9.0 * bulk * SHEAR);
            let stretch = readout(&frame, "Stretch of the block")?;
            close(stretch, strain * LENGTH * 1e3, 1e-6 * stretch)?;
            close(
                readout(&frame, "Change of volume")?,
                100.0 * stress / (3.0 * bulk),
                1e-6,
            )?;
            // Harder to squeeze, slower to solve: the count never falls.
            let iterations = readout(&frame, "Conjugate-gradient iterations")?;
            assert!(iterations >= previous, "{iterations} after {previous}");
            previous = iterations;
            if sample == 0 {
                first = iterations;
            }
            press(lab.as_mut(), 1)?;
        }
        assert!(
            previous > 5.0 * first,
            "mesh {mesh}: {first} iterations rose only to {previous}"
        );
        // The plotted stretch approaches the line for tissue that keeps its volume.
        let frame = lab.frame();
        let limit = curve(&frame, "stretch", "tissue whose volume cannot change")?;
        let model = curve(&frame, "stretch", "the block")?;
        let (Some(line), Some(last)) = (limit.first(), model.last()) else {
            return Err("the stretch plot is empty".into());
        };
        close(line[1], stress / (3.0 * SHEAR) * LENGTH * 1e3, 1e-9)?;
        close(last[1], line[1], 1e-5)?;
        assert_eq!(model.len(), 11);
    }
    Ok(())
}

// --------------------------------------------------------- step halving

const RULES: [&str; 5] = [
    "Explicit Euler",
    "Semi-implicit Euler",
    "Backward Euler",
    "TR-BDF2",
    "Runge–Kutta 4",
];

fn error_of(frame: &Frame, rule: &str) -> Result<f64, String> {
    readout(frame, &format!("{rule}: size of the angle error"))
}

fn factor_of(frame: &Frame, rule: &str) -> Result<f64, String> {
    readout(frame, &format!("{rule}: the last halving divided it by"))
}

#[test]
fn step_halving_lab_reproduces_the_table_of_the_time_stepping_chapter() -> TestResult {
    // Angle errors 0.48 s after release from 60°, as tabulated in "Stepping
    // through time" for steps of 20, 10 and 5 ms.
    let table = [
        (20.0, [4.62, 2.06, 0.000_084]),
        (10.0, [2.36, 1.03, 0.000_005_0]),
        (5.0, [1.19, 0.51, 0.000_000_30]),
    ];
    let mut lab = create("step-halving")?;
    for (step, [explicit, semi_implicit, runge_kutta]) in table {
        let frame = lab.frame();
        close(readout(&frame, "Step size")?, step, 1e-12)?;
        close(
            readout(&frame, "Steps to reach 0.48 s")?,
            480.0 / step,
            1e-9,
        )?;
        close(error_of(&frame, "Explicit Euler")?, explicit, 0.005)?;
        close(
            error_of(&frame, "Semi-implicit Euler")?,
            semi_implicit,
            0.005,
        )?;
        close(
            error_of(&frame, "Runge–Kutta 4")?,
            runge_kutta,
            0.02 * runge_kutta,
        )?;
        press(lab.as_mut(), 1)?;
    }
    // The two implicit rules at 20 ms, as this part's chapters quote them.
    let frame = create("step-halving")?.frame();
    close(error_of(&frame, "Backward Euler")?, 4.85, 0.005)?;
    close(error_of(&frame, "TR-BDF2")?, 0.0421, 5e-5)?;
    close(factor_of(&frame, "TR-BDF2")?, 4.03, 0.005)?;
    Ok(())
}

#[test]
fn each_rule_divides_its_error_by_two_to_the_power_of_its_order() -> TestResult {
    // First-order rules by 2, the second-order rule by 4, the fourth-order
    // rule by 16, whatever the swing.
    let expected = [2.0, 2.0, 2.0, 4.0, 16.0];
    for start in [5.0, 60.0, 170.0] {
        let mut lab = create("step-halving")?;
        lab.set("start", start)?;
        press(lab.as_mut(), 10)?;
        let frame = lab.frame();
        close(readout(&frame, "Step size")?, 1.25, 1e-12)?;
        assert!(frame.notice.starts_with("The step has been halved"));
        for (rule, factor) in RULES.iter().zip(expected) {
            close(factor_of(&frame, rule)?, factor, 0.03 * factor)?;
            // The plotted factors settle on the same value as the step shrinks.
            let plotted = curve(&frame, "factor", rule)?;
            assert_eq!(plotted.len(), 5, "{rule}");
            let last = plotted.last().ok_or("no plotted factor")?;
            close(last[1], factor_of(&frame, rule)?, 1e-12)?;
        }
        // Each of the last three halvings has gained every rule the decimal
        // places its order promises: log₁₀ 2 × order apiece.
        for (rule, order) in RULES.iter().zip([1.0, 1.0, 1.0, 2.0, 4.0]) {
            let digits = curve(&frame, "digits", rule)?;
            let (Some(before), Some(last)) = (digits.get(2), digits.get(5)) else {
                return Err("too few digits plotted".into());
            };
            close(
                last[1] - before[1],
                3.0 * 2f64.log10() * order,
                0.04 * order,
            )?;
        }
    }
    Ok(())
}
