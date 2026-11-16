//! The laboratory of "Tissue and skeleton together": the chapter's worked
//! example read back through the lab's readouts, and the lab's swing checked
//! against the account of work and against a spring and damper with the
//! joint's own stiffness and damping.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;

use biomech_labs::view::Frame;
use biomech_labs::{create, Lab};

type TestResult = Result<(), Box<dyn Error>>;

/// The forearm of the lab: rotational inertia about the hinge (0.005 kg·m²
/// about its centre of mass, 1.5 kg at 0.15 m), and its weight times the
/// distance of its centre of mass from the hinge, g = 9.81 m/s².
const INERTIA: f64 = 0.005 + 1.5 * 0.15 * 0.15;
const WEIGHT_TIMES_ARM: f64 = 1.5 * 9.81 * 0.15;
/// Index of each time step in the lab's choice control.
const STEP_4_MS: f64 = 2.0;
const STEP_8_MS: f64 = 3.0;
const STEP_16_MS: f64 = 4.0;
const STEP_256_MS: f64 = 8.0;
const STEP_320_MS: f64 = 9.0;

fn lab() -> Result<Box<dyn Lab>, Box<dyn Error>> {
    Ok(create("tissue-skeleton")?)
}

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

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

/// Plays the run to its end.
fn run_to_end(lab: &mut dyn Lab) -> TestResult {
    loop {
        let before = readout(&lab.frame(), "Steps taken")?;
        press(lab, 1)?;
        if readout(&lab.frame(), "Steps taken")? == before {
            return Ok(());
        }
    }
}

/// What the readouts say of one instant.
struct State {
    angle: f64,
    velocity: f64,
    acceleration: f64,
    tissue: f64,
    weight: f64,
}

fn state(frame: &Frame) -> Result<State, String> {
    Ok(State {
        angle: readout(frame, "Angle")?,
        velocity: readout(frame, "Angular velocity")?,
        acceleration: readout(frame, "Angular acceleration")?,
        tissue: readout(frame, "Torque of the tissue on the forearm")?,
        weight: readout(frame, "Torque of the weight")?,
    })
}

#[test]
fn the_worked_example_two_steps_by_hand() -> TestResult {
    let mut lab = lab()?;
    let h = 0.008;
    let start = lab.frame();
    close(readout(&start, "Time step")?, 8.0, 1e-12)?;
    let s0 = state(&start)?;
    // The forearm is let go from rest at 0.2 rad, the tissue held still.
    close(s0.angle, 0.2, 1e-12)?;
    close(s0.velocity, 0.0, 1e-12)?;
    close(s0.tissue, 0.7573, 5e-5)?;
    close(s0.weight, -WEIGHT_TIMES_ARM * 0.2_f64.sin(), 1e-12)?;
    close(s0.weight, -0.4385, 5e-5)?;
    // Acceleration: the moments added, over the rotational inertia.
    close(INERTIA, 0.03875, 1e-12)?;
    close(s0.acceleration, (s0.tissue + s0.weight) / INERTIA, 1e-9)?;
    close(s0.acceleration, 8.227, 5e-4)?;

    // Step 1. The angle is moved on first, from what is known at the start.
    press(lab.as_mut(), 1)?;
    let one = lab.frame();
    let s1 = state(&one)?;
    close(s1.angle, s0.angle + 0.5 * h * h * s0.acceleration, 1e-12)?;
    close(s1.angle - s0.angle, 0.000_263_3, 5e-8)?;
    // The tissue solved once at that angle gives its moment there.
    close(s1.tissue, 0.7566, 5e-5)?;
    close(s1.weight, -0.4391, 5e-5)?;
    close(s1.acceleration, (s1.tissue + s1.weight) / INERTIA, 1e-9)?;
    close(s1.acceleration, 8.195, 5e-4)?;
    // The velocity is finished with the mean of the two accelerations.
    close(
        s1.velocity,
        0.5 * h * (s0.acceleration + s1.acceleration),
        1e-12,
    )?;
    close(s1.velocity, 0.06569, 5e-6)?;
    // The account: work by the trapezoid rule, and the forearm's gain.
    let work = 0.5 * (s0.tissue + s1.tissue) * (s1.angle - s0.angle);
    close(
        readout(&one, "Work of the tissue on the forearm")?,
        1e3 * work,
        1e-9,
    )?;
    close(1e3 * work, 0.1993, 5e-5)?;
    let gain = 0.5 * INERTIA * s1.velocity * s1.velocity
        + WEIGHT_TIMES_ARM * (s0.angle.cos() - s1.angle.cos());
    close(
        readout(&one, "Gain in the forearm's kinetic and potential energy")?,
        1e3 * gain,
        1e-9,
    )?;
    close(
        1e3 * 0.5 * INERTIA * s1.velocity * s1.velocity,
        0.0836,
        5e-5,
    )?;
    close(
        1e3 * WEIGHT_TIMES_ARM * (s0.angle.cos() - s1.angle.cos()),
        0.1155,
        5e-5,
    )?;
    close(1e3 * gain, 0.1991, 5e-5)?;
    close(
        readout(&one, "Gain less work: not accounted for")?,
        -0.000_17,
        5e-6,
    )?;
    // The fibres delivered the work less what the tissue gave back from store.
    close(readout(&one, "Work delivered by the fibres")?, 0.1787, 5e-5)?;
    close(
        readout(&one, "Gain in the energy stored in the tissue")?,
        -0.0206,
        5e-5,
    )?;
    close(
        readout(
            &one,
            "Fibres' work less work on the forearm and energy stored",
        )?,
        0.0,
        1e-6,
    )?;

    // Step 2 starts from the state step 1 ended in.
    press(lab.as_mut(), 1)?;
    let s2 = state(&lab.frame())?;
    close(
        s2.angle,
        s1.angle + h * s1.velocity + 0.5 * h * h * s1.acceleration,
        1e-12,
    )?;
    close(s2.angle, 0.201_05, 5e-6)?;
    close(s2.tissue, 0.7553, 5e-5)?;
    close(s2.velocity, 0.1309, 5e-5)?;
    Ok(())
}

#[test]
fn the_joint_about_its_balance_and_its_two_step_limits() -> TestResult {
    let frame = lab()?.frame();
    let balance = readout(
        &frame,
        "Angle where the tissue held still balances the weight",
    )?;
    close(balance, 0.3851, 5e-5)?;
    let stiffness = readout(&frame, "Stiffness of the joint about that angle")?;
    close(stiffness, 1.743, 5e-4)?;
    // Most of it is the weight's: its moment grows as the forearm rises.
    close(WEIGHT_TIMES_ARM * balance.cos(), 2.046, 5e-4)?;
    let damping = readout(&frame, "Damping of the joint by the fibres' speed")?;
    close(damping, 0.0345, 5e-5)?;
    let stiffness_limit = readout(&frame, "Longest stable step for that stiffness, 2√(I/k)")?;
    close(
        stiffness_limit,
        1e3 * 2.0 * (INERTIA / stiffness).sqrt(),
        1e-9,
    )?;
    close(stiffness_limit, 298.2, 0.05)?;
    let damping_limit = readout(&frame, "Longest stable step for that damping, 2I/c")?;
    close(damping_limit, 2.0 * INERTIA / damping, 1e-12)?;
    close(damping_limit, 2.25, 5e-3)?;
    Ok(())
}

/// Points of a plotted curve.
type Curve = Vec<[f64; 2]>;

/// The run's angle and the swing of the spring and damper, sampled.
fn angle_curves(frame: &Frame) -> Result<(Curve, Curve), String> {
    Ok((
        curve(frame, "angle", "the forearm")?,
        curve(
            frame,
            "angle",
            "a spring and damper with the joint's stiffness and damping",
        )?,
    ))
}

/// The turning points of a sampled swing: where the angle stops rising or
/// falling.
fn turning_points(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points
        .windows(3)
        .filter(|w| (w[1][1] - w[0][1]) * (w[2][1] - w[1][1]) <= 0.0 && w[1][0] > 0.0)
        .map(|w| w[1])
        .collect()
}

#[test]
fn the_swing_is_that_of_a_spring_and_damper_with_the_joints_stiffness_and_damping() -> TestResult {
    // An independent prediction: with the joint's stiffness k and damping c
    // measured about the balance (the tissue held still, and one slow time
    // step), the linear equation I q̈ + c q̇ + k (q − q_b) = 0 has a period
    // 2π / √(k/I − (c/2I)²) and shrinks each half swing by
    // exp(−π σ / ω), with σ = c / 2I and ω that frequency.
    let mut lab = lab()?;
    run_to_end(lab.as_mut())?;
    let frame = lab.frame();
    let balance = readout(
        &frame,
        "Angle where the tissue held still balances the weight",
    )?;
    let stiffness = readout(&frame, "Stiffness of the joint about that angle")?;
    let damping = readout(&frame, "Damping of the joint by the fibres' speed")?;
    let sigma = damping / (2.0 * INERTIA);
    let omega = (stiffness / INERTIA - sigma * sigma).sqrt();
    let period = 2.0 * std::f64::consts::PI / omega;
    let shrink = (-std::f64::consts::PI * sigma / omega).exp();
    close(period, 0.939, 5e-4)?;
    close(shrink, 0.811, 5e-4)?;

    let (run, spring) = angle_curves(&frame)?;
    let turns = turning_points(&run);
    assert!(turns.len() >= 4, "turning points {turns:?}");
    // Swings of the simulated forearm, measured from the balance.
    let swings: Vec<f64> = turns.iter().map(|p| (p[1] - balance).abs()).collect();
    let first_shrink = swings[1] / swings[0];
    let period_run = turns[2][0] - turns[0][0];
    println!(
        "turning points {turns:?}; period {period_run:.4} s against {period:.4} s; \
         shrink {first_shrink:.4} against {shrink:.4}"
    );
    close(period_run, 0.944, 1e-9)?;
    close(first_shrink, 0.815, 5e-4)?;
    for pair in swings.windows(2) {
        close(pair[1] / pair[0], shrink, 0.03)?;
    }
    close(period_run / period, 1.0, 0.03)?;
    // On the way up the muscle pulls less than held still, on the way down
    // more.
    let held = curve(&frame, "torque", "the tissue held still")?;
    let held_at = |angle: f64| -> Option<f64> {
        held.windows(2)
            .find(|w| w[0][0] <= angle && angle <= w[1][0])
            .map(|w| w[0][1] + (w[1][1] - w[0][1]) * (angle - w[0][0]) / (w[1][0] - w[0][0]))
    };
    let path = curve(&frame, "torque", "this run")?;
    for (index, point) in path.iter().enumerate() {
        let time = 0.008 * index as f64;
        let Some(still) = held_at(point[0]) else {
            continue;
        };
        if time > 0.05 && time < 0.42 {
            assert!(
                point[1] < still,
                "rising at {time} s: {point:?} against {still}"
            );
        }
        if time > 0.51 && time < 0.89 {
            assert!(
                point[1] > still,
                "falling at {time} s: {point:?} against {still}"
            );
        }
    }
    // The first rise: from 0.2 rad to 0.534, where the spring and damper
    // reach 0.535.
    close(turns[0][1], 0.534, 5e-4)?;
    close(turns[0][0], 0.464, 1e-9)?;
    close(turns[1][1], 0.263, 5e-4)?;
    let spring_top = spring
        .iter()
        .map(|p| p[1])
        .fold(f64::NEG_INFINITY, f64::max);
    close(spring_top, 0.535, 5e-4)?;
    Ok(())
}

/// Runs the lab to its end with time step `choice` and returns the share of
/// the forearm's account left unaccounted for, the fibres' account, the
/// Newton iterations of the run and the final angle.
fn whole_run(choice: f64) -> Result<(f64, f64, f64, f64), Box<dyn Error>> {
    let mut lab = lab()?;
    lab.set("step", choice)?;
    run_to_end(lab.as_mut())?;
    let frame = lab.frame();
    Ok((
        readout(&frame, "Gain less work: not accounted for")?,
        readout(
            &frame,
            "Fibres' work less work on the forearm and energy stored",
        )?,
        readout(&frame, "Newton steps in the run")?,
        readout(&frame, "Work of the tissue on the forearm")?,
    ))
}

#[test]
fn the_account_closes_to_second_order_in_the_time_step() -> TestResult {
    // The conservation of energy: over the whole run the forearm's gain in
    // energy equals the work of the tissue on it, to an error that falls
    // fourfold each time the step is halved, and the fibres' work equals
    // that work plus the gain in stored energy.
    let (fine, fine_fibres, fine_cost, _) = whole_run(STEP_4_MS)?;
    let (middle, middle_fibres, middle_cost, work) = whole_run(STEP_8_MS)?;
    let (coarse, coarse_fibres, coarse_cost, _) = whole_run(STEP_16_MS)?;
    println!(
        "unaccounted {fine:.6} {middle:.6} {coarse:.6} mJ; fibres {fine_fibres:.2e} \
         {middle_fibres:.2e} {coarse_fibres:.2e} mJ; iterations {fine_cost} {middle_cost} \
         {coarse_cost}; work {work:.3} mJ"
    );
    close(work, 94.94, 0.005)?;
    let mut lab = lab()?;
    run_to_end(lab.as_mut())?;
    let end = lab.frame();
    close(readout(&end, "Work delivered by the fibres")?, 92.04, 0.005)?;
    close(
        readout(&end, "Gain in the energy stored in the tissue")?,
        -2.90,
        0.005,
    )?;
    close(fine, -0.00497, 5e-6)?;
    close(middle, -0.0199, 5e-5)?;
    close(coarse, -0.0799, 5e-5)?;
    close(middle / fine, 4.0, 0.1)?;
    close(coarse / middle, 4.0, 0.1)?;
    close(fine_fibres, 0.000_22, 5e-6)?;
    close(middle_fibres, 0.0009, 5e-5)?;
    close(coarse_fibres, 0.003_65, 5e-6)?;
    // Halving the step does not halve the work: the search starts nearer
    // its answer.
    close(fine_cost, 1096.0, 0.5)?;
    close(middle_cost, 722.0, 0.5)?;
    close(coarse_cost, 444.0, 0.5)?;
    Ok(())
}

#[test]
fn past_the_stiffness_limit_the_swing_doubles_and_turns_over_at_every_step() -> TestResult {
    // At 256 ms, below 2√(I/k) = 298 ms, the swing is crude but stays in
    // bounds. At 320 ms, above it, each step multiplies the distance from
    // the balance by about the root of λ² − (2 − h² k / I) λ + 1 = 0 that
    // is larger in size.
    let mut lab = lab()?;
    let frame = lab.frame();
    let balance = readout(
        &frame,
        "Angle where the tissue held still balances the weight",
    )?;
    let stiffness = readout(&frame, "Stiffness of the joint about that angle")?;
    lab.set("step", STEP_256_MS)?;
    let mut searches = Vec::new();
    for _ in 0..8 {
        press(lab.as_mut(), 1)?;
        searches.push(readout(
            &lab.frame(),
            "Newton steps in the last tissue solve",
        )?);
    }
    println!("256 ms: Newton steps of each search {searches:?}");
    // The fewest were 17 (of 34, 37, 17, 42, 40, 34, 28, 34) until commit
    // 3c10f8f2 (2026-11-15) assembled each brick's stiffness in another
    // order and kept an element's own stiffness when it is positive but for
    // rounding instead of clipping it by an eigensolution: the matrices
    // differ by rounding, the searches take other paths (33, 28, 25, 37, 42,
    // 26, 29, 34), and the swing below is the same to the digits held. The
    // chapter's "between 17 and 42" is to follow.
    close(
        searches.iter().copied().fold(f64::INFINITY, f64::min),
        25.0,
        0.5,
    )?;
    close(searches.iter().copied().fold(0.0, f64::max), 42.0, 0.5)?;
    run_to_end(lab.as_mut())?;
    let crude = lab.frame();
    assert!(crude.notice.contains("reached"), "{}", crude.notice);
    let (run, _) = angle_curves(&crude)?;
    let widest = run
        .iter()
        .map(|p| (p[1] - balance).abs())
        .fold(0.0, f64::max);
    assert!(widest < 0.2, "the 256 ms run strayed {widest} rad");

    lab.set("step", STEP_320_MS)?;
    let h: f64 = 0.32;
    let b = 2.0 - h * h * stiffness / INERTIA;
    let larger = (b - (b * b - 4.0).sqrt()) / 2.0;
    close(larger, -2.14, 5e-3)?;
    let mut distances = Vec::new();
    for _ in 0..3 {
        press(lab.as_mut(), 1)?;
        distances.push(readout(&lab.frame(), "Angle")? - balance);
    }
    println!("320 ms: distances from the balance {distances:?}");
    for (found, expected) in distances.iter().zip([0.236, -0.559, 1.162]) {
        close(*found, expected, 5e-4)?;
    }
    // The run stops at the third step: the forearm has been thrown out.
    assert!(
        lab.frame().notice.contains("thrown"),
        "{}",
        lab.frame().notice
    );
    for pair in distances.windows(2) {
        let ratio = pair[1] / pair[0];
        assert!(ratio < -1.5 && ratio > -2.6, "ratio {ratio}");
    }
    run_to_end(lab.as_mut())?;
    assert!(
        lab.frame().notice.contains("thrown"),
        "{}",
        lab.frame().notice
    );
    Ok(())
}
