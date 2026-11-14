//! Labs of the rigid-mechanics part: each chapter's worked example read back
//! through its lab, and each lab checked against an independent result.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;
use std::f64::consts::PI;

use biomech_labs::view::{Frame, SeriesKind};
use biomech_labs::{create, Lab};

type TestResult = Result<(), Box<dyn Error>>;

/// Free-fall acceleration, rod length and weight mass shared by the worked examples.
const G: f64 = 9.81;
const ROD: f64 = 0.35;
const MASS: f64 = 2.0;

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

/// The points of one series of one plot.
fn curve(frame: &Frame, plot: &str, kind: SeriesKind) -> Result<Vec<[f64; 2]>, String> {
    frame
        .plots
        .iter()
        .find(|p| p.name == plot)
        .and_then(|p| p.series.iter().find(|s| s.kind == kind))
        .map(|s| s.points.clone())
        .ok_or_else(|| format!("plot {plot} has no {kind:?} series"))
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

/// Advances a lab in display-sized pieces, as the viewer does while playing.
fn play(lab: &mut dyn Lab, seconds: f64) -> TestResult {
    let frames = (seconds * 240.0).round() as u32;
    for _ in 0..frames {
        lab.advance(1.0 / 240.0)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- force

#[test]
fn force_lab_reproduces_the_worked_example() -> TestResult {
    // 4 N on 2 kg from rest: a = 2 m/s²; after 2 s, v = 4 m/s, x = 4 m, work = kinetic = 16 J.
    let mut lab = create("force")?;
    lab.advance(2.0)?;
    let frame = lab.frame();
    close(readout(&frame, "Acceleration")?, 2.0, 1e-12)?;
    close(readout(&frame, "Velocity")?, 4.0, 1e-12)?;
    close(readout(&frame, "Position")?, 4.0, 1e-12)?;
    close(readout(&frame, "Work done by the force")?, 16.0, 1e-12)?;
    close(readout(&frame, "Kinetic energy")?, 16.0, 1e-12)?;
    Ok(())
}

#[test]
fn force_lab_work_equals_kinetic_energy_for_any_force_and_mass() -> TestResult {
    // The work–energy relation holds whatever the settings and the time.
    for (force, mass, seconds) in [(-7.5, 0.5, 1.3), (0.5, 10.0, 9.0), (10.0, 3.5, 0.2)] {
        let mut lab = create("force")?;
        lab.set("force", force)?;
        lab.set("mass", mass)?;
        lab.advance(seconds)?;
        let frame = lab.frame();
        let (work, kinetic) = (
            readout(&frame, "Work done by the force")?,
            readout(&frame, "Kinetic energy")?,
        );
        close(work, kinetic, 1e-9 * kinetic.max(1.0))?;
        assert!(kinetic > 0.0);
    }
    Ok(())
}

// --------------------------------------------------------------- torque

#[test]
fn torque_lab_reproduces_the_worked_example() -> TestResult {
    // 4 N applied 0.30 m from the pivot at 30° to the rod: lever arm 0.15 m, torque 0.6 N·m.
    let mut lab = create("torque")?;
    let frame = lab.frame();
    close(readout(&frame, "Direction of the force")?, 30.0, 1e-12)?;
    close(readout(&frame, "Lever arm")?, 0.15, 1e-12)?;
    close(readout(&frame, "Torque about the pivot")?, 0.6, 1e-12)?;
    // The same push at right angles to the rod: lever arm 0.30 m, torque 1.2 N·m.
    lab.set("direction", 90.0)?;
    let frame = lab.frame();
    close(readout(&frame, "Lever arm")?, 0.30, 1e-12)?;
    close(readout(&frame, "Torque about the pivot")?, 1.2, 1e-12)?;
    // Aimed along the rod, toward the pivot, it has no lever arm and no torque.
    lab.set("direction", 180.0)?;
    let frame = lab.frame();
    close(readout(&frame, "Lever arm")?, 0.0, 1e-12)?;
    close(readout(&frame, "Torque about the pivot")?, 0.0, 1e-12)?;
    Ok(())
}

#[test]
fn torque_lab_matches_the_sine_formula_through_a_whole_turn_of_the_force() -> TestResult {
    let mut lab = create("torque")?;
    for (distance, force) in [(0.05, 6.0), (0.35, 2.5), (0.2, 0.5)] {
        lab.set("distance", distance)?;
        lab.set("force", force)?;
        lab.set("direction", 0.0)?;
        // Swing the force all the way round, checking the closed form at every instant:
        // torque = distance × force × sin(direction), lever arm = distance × |sin(direction)|.
        let mut largest = (0.0, 0.0);
        for _ in 0..2000 {
            let frame = lab.frame();
            let direction = readout(&frame, "Direction of the force")?;
            let torque = readout(&frame, "Torque about the pivot")?;
            let sine = direction.to_radians().sin();
            close(torque, distance * force * sine, 1e-12)?;
            close(readout(&frame, "Lever arm")?, distance * sine.abs(), 1e-12)?;
            if torque > largest.1 {
                largest = (direction, torque);
            }
            if !frame.notice.is_empty() {
                break;
            }
            lab.advance(1.0 / 60.0)?;
        }
        let frame = lab.frame();
        close(readout(&frame, "Direction of the force")?, 360.0, 1e-12)?;
        assert!(!frame.notice.is_empty(), "the sweep should end at 360°");
        // The force turns the rod hardest when it is at right angles to the rod.
        close(largest.0, 90.0, 1e-9)?;
        close(largest.1, distance * force, 1e-12)?;
        // The plotted cross-product curve is the plotted lever-arm formula.
        let model = curve(&frame, "direction", SeriesKind::Model)?;
        let formula = curve(&frame, "direction", SeriesKind::Exact)?;
        assert_eq!(model.len(), formula.len());
        for (a, b) in model.iter().zip(&formula) {
            close(a[1], b[1], 1e-12)?;
        }
    }
    Ok(())
}

// -------------------------------------------------------------- holding

#[test]
fn holding_lab_reproduces_the_worked_example() -> TestResult {
    // 2 kg held 0.35 m from the elbow, forearm horizontal:
    // weight 19.62 N, lever arm 0.35 m, torque 6.867 N·m.
    let mut lab = create("holding")?;
    let frame = lab.frame();
    close(readout(&frame, "Elbow angle")?, 90.0, 1e-12)?;
    close(readout(&frame, "Weight of the mass")?, 19.62, 1e-12)?;
    close(readout(&frame, "Lever arm of the weight")?, 0.35, 1e-12)?;
    close(
        readout(&frame, "Torque of the weight about the elbow")?,
        -6.867,
        1e-12,
    )?;
    close(
        readout(&frame, "Elbow torque needed to hold it")?,
        6.867,
        1e-12,
    )?;
    // Forearm 30° from hanging straight down: lever arm 0.175 m, torque 3.4335 N·m.
    lab.set("angle", 30.0)?;
    let frame = lab.frame();
    close(readout(&frame, "Lever arm of the weight")?, 0.175, 1e-12)?;
    close(
        readout(&frame, "Elbow torque needed to hold it")?,
        3.4335,
        1e-12,
    )?;
    Ok(())
}

#[test]
fn holding_lab_balances_the_weight_and_peaks_with_the_forearm_horizontal() -> TestResult {
    let mut lab = create("holding")?;
    lab.set("mass", 3.5)?;
    lab.set("angle", 0.0)?;
    // Raise the forearm through its whole range, checking statics at every instant.
    let mut hardest = (0.0, 0.0);
    for _ in 0..2000 {
        let frame = lab.frame();
        let angle = readout(&frame, "Elbow angle")?;
        let elbow = readout(&frame, "Elbow torque needed to hold it")?;
        let weight = readout(&frame, "Torque of the weight about the elbow")?;
        // Balance: the two torques about the elbow add to zero.
        close(elbow + weight, 0.0, 1e-12)?;
        // Closed form: m g L sin(angle).
        close(elbow, 3.5 * G * ROD * angle.to_radians().sin(), 1e-12)?;
        if elbow > hardest.1 {
            hardest = (angle, elbow);
        }
        if !frame.notice.is_empty() {
            break;
        }
        lab.advance(1.0 / 60.0)?;
    }
    let frame = lab.frame();
    close(readout(&frame, "Elbow angle")?, 150.0, 1e-12)?;
    assert!(!frame.notice.is_empty(), "the curl should end at 150°");
    close(hardest.0, 90.0, 0.26)?;
    close(hardest.1, 3.5 * G * ROD, 1e-4)?;
    // The plotted model curve agrees with the plotted formula everywhere.
    let model = curve(&frame, "holding", SeriesKind::Model)?;
    let formula = curve(&frame, "holding", SeriesKind::Exact)?;
    assert_eq!(model.len(), formula.len());
    for (a, b) in model.iter().zip(&formula) {
        close(a[1], b[1], 1e-12)?;
    }
    Ok(())
}

// --------------------------------------------------- rotational inertia

#[test]
fn rotational_inertia_lab_reproduces_the_worked_example() -> TestResult {
    // 2 kg at 0.35 m on a light rod: I = 0.245 kg·m². A torque of 0.6 N·m gives
    // 0.6 ÷ 0.245 = 2.449 rad/s², so after 2 s: 4.898 rad/s and 4.898 rad.
    let mut lab = create("rotational-inertia")?;
    let frame = lab.frame();
    close(readout(&frame, "Rotational inertia")?, 0.245, 1e-12)?;
    close(readout(&frame, "Angular acceleration")?, 0.6 / 0.245, 1e-12)?;
    play(lab.as_mut(), 2.0)?;
    let frame = lab.frame();
    close(frame.time, 2.0, 1e-9)?;
    close(readout(&frame, "Angular velocity")?, 1.2 / 0.245, 1e-9)?;
    close(readout(&frame, "Angle turned")?, 1.2 / 0.245, 1e-9)?;
    // Half the distance: a quarter of the inertia, four times the acceleration.
    lab.set("distance", 0.175)?;
    let frame = lab.frame();
    close(readout(&frame, "Rotational inertia")?, 0.06125, 1e-12)?;
    close(
        readout(&frame, "Angular acceleration")?,
        4.0 * 0.6 / 0.245,
        1e-9,
    )?;
    // A 1.2 kg rod adds ⅓ × 1.2 × 0.35² = 0.049 kg·m².
    lab.set("distance", 0.35)?;
    lab.set("rod", 1.2)?;
    let frame = lab.frame();
    close(readout(&frame, "Rotational inertia")?, 0.294, 1e-12)?;
    close(readout(&frame, "Angular acceleration")?, 0.6 / 0.294, 1e-12)?;
    Ok(())
}

#[test]
fn rotational_inertia_lab_obeys_the_sum_formula_and_the_work_energy_relation() -> TestResult {
    for (torque, distance, mass, rod) in [
        (1.5, 0.1, 1.0, 0.0),
        (0.3, 0.25, 4.5, 2.2),
        (0.9, 0.35, 5.0, 3.0),
    ] {
        let mut lab = create("rotational-inertia")?;
        lab.set("torque", torque)?;
        lab.set("distance", distance)?;
        lab.set("mass", mass)?;
        lab.set("rod", rod)?;
        // Closed form: a uniform rod about its end plus a point mass.
        let inertia = rod * ROD * ROD / 3.0 + mass * distance * distance;
        let frame = lab.frame();
        close(readout(&frame, "Rotational inertia")?, inertia, 1e-12)?;
        close(
            readout(&frame, "Angular acceleration")?,
            torque / inertia,
            1e-9,
        )?;
        play(lab.as_mut(), 0.4)?;
        let frame = lab.frame();
        let (speed, angle) = (
            readout(&frame, "Angular velocity")?,
            readout(&frame, "Angle turned")?,
        );
        // Closed-form motion from rest under a steady torque.
        close(speed, torque / inertia * frame.time, 1e-9 * speed.abs())?;
        close(
            angle,
            0.5 * torque / inertia * frame.time.powi(2),
            1e-9 * angle.abs(),
        )?;
        // Conservation: the work done by the torque is the kinetic energy gained.
        let (work, kinetic) = (
            readout(&frame, "Work done by the torque")?,
            readout(&frame, "Kinetic energy")?,
        );
        close(work, kinetic, 1e-9 * kinetic)?;
        close(kinetic, 0.5 * inertia * speed * speed, 1e-9 * kinetic)?;
    }
    Ok(())
}

// --------------------------------------------------------------- energy

#[test]
fn energy_lab_reproduces_the_worked_example() -> TestResult {
    // Released from 60°: height 0.35 × (1 − cos 60°) = 0.175 m, potential energy
    // 2 × 9.81 × 0.175 = 3.4335 J; at the bottom all of it is kinetic, so the
    // speed there is √(2 × 9.81 × 0.175) = 1.853 m/s.
    let mut lab = create("energy")?;
    let frame = lab.frame();
    close(
        readout(&frame, "Height above the lowest point")?,
        0.175,
        1e-12,
    )?;
    close(readout(&frame, "Potential energy")?, 3.4335, 1e-12)?;
    close(readout(&frame, "Kinetic energy")?, 0.0, 1e-12)?;
    let (mut top_speed, mut lowest) = (0.0_f64, f64::INFINITY);
    // Two seconds in half-millisecond pieces: more than one full swing.
    for _ in 0..4000 {
        lab.advance(0.0005)?;
        let frame = lab.frame();
        top_speed = top_speed.max(readout(&frame, "Speed of the weight")?);
        lowest = lowest.min(readout(&frame, "Height above the lowest point")?);
    }
    close(top_speed, (2.0 * G * 0.175_f64).sqrt(), 1e-5)?;
    close(top_speed, 1.853, 5e-4)?;
    close(lowest, 0.0, 1e-5)?;
    Ok(())
}

#[test]
fn energy_lab_conserves_energy_and_accounts_for_what_damping_removes() -> TestResult {
    // Without damping, kinetic + potential stays at its starting value.
    let mut lab = create("energy")?;
    lab.set("start", 135.0)?;
    let start = readout(&lab.frame(), "Potential energy")?;
    // The lab reports energies to the nearest microjoule, so two readouts of
    // the same energy can differ by one.
    close(
        start,
        MASS * G * ROD * (1.0 - f64::to_radians(135.0).cos()),
        5e-7,
    )?;
    for _ in 0..600 {
        lab.advance(1.0 / 60.0)?;
        let frame = lab.frame();
        close(readout(&frame, "Kinetic + potential")?, start, 2e-6)?;
        close(readout(&frame, "Lost to damping, as heat")?, 0.0, 1e-12)?;
        // The plotted point lies on the energy-conservation curve: ½ m v² = m g (h₀ − h).
        let speed = readout(&frame, "Speed of the weight")?;
        let height = readout(&frame, "Height above the lowest point")?;
        close(0.5 * MASS * speed * speed + MASS * G * height, start, 2e-6)?;
    }
    // With damping, mechanical energy only ever falls, and the loss is exactly
    // what the damping torque's power, integrated separately, says it removed.
    lab.set("damping", 0.1)?;
    let mut previous = readout(&lab.frame(), "Kinetic + potential")?;
    for _ in 0..1200 {
        lab.advance(1.0 / 60.0)?;
        let frame = lab.frame();
        let mechanical = readout(&frame, "Kinetic + potential")?;
        assert!(mechanical <= previous + 1e-9, "mechanical energy rose");
        previous = mechanical;
        close(readout(&frame, "All three together")?, start, 2e-6)?;
    }
    let lost = readout(&lab.frame(), "Lost to damping, as heat")?;
    assert!(lost > 0.5 * start, "damping removed only {lost} J");
    Ok(())
}

// -------------------------------------------------------- time stepping

/// Index of each stepping rule and step size in the lab's choice controls.
const EXPLICIT: f64 = 0.0;
const SEMI_IMPLICIT: f64 = 1.0;
const RK4: f64 = 2.0;
const STEP_5_MS: f64 = 1.0;
const STEP_20_MS: f64 = 3.0;
const STEP_320_MS: f64 = 7.0;
const STEP_640_MS: f64 = 8.0;

#[test]
fn time_stepping_lab_reproduces_the_hand_worked_euler_steps() -> TestResult {
    // Released from 60° with a 20 ms step. Angular acceleration at 60°:
    // −(9.81 ÷ 0.35) × sin 60° = −24.2735 rad/s².
    let alpha = -(G / ROD) * f64::to_radians(60.0).sin();
    close(alpha, -24.2735, 5e-5)?;
    let mut lab = create("time-stepping")?;
    let step = lab.describe().frame_seconds * 6.0;
    close(step, 0.02, 1e-12)?;
    // Step 1: the angle moves with the old velocity (zero); the velocity changes.
    lab.advance(step)?;
    let frame = lab.frame();
    close(readout(&frame, "Steps taken")?, 1.0, 0.0)?;
    close(readout(&frame, "Angle")?, 60.0, 1e-9)?;
    close(readout(&frame, "Angular velocity")?, 0.02 * alpha, 1e-12)?;
    close(readout(&frame, "Angular velocity")?, -0.4855, 5e-5)?;
    // Having velocity but no lower height, it has gained 0.0289 J from nowhere.
    close(readout(&frame, "Energy")? - 3.4335, 0.0289, 5e-5)?;
    // Step 2: the angle moves with the velocity from step 1.
    lab.advance(step)?;
    let frame = lab.frame();
    close(readout(&frame, "Steps taken")?, 2.0, 0.0)?;
    close(
        readout(&frame, "Angle")?,
        (PI / 3.0 + 0.02 * 0.02 * alpha).to_degrees(),
        1e-9,
    )?;
    close(readout(&frame, "Angle")?, 59.444, 5e-4)?;
    close(
        readout(&frame, "Angular velocity")?,
        2.0 * 0.02 * alpha,
        1e-12,
    )?;
    close(readout(&frame, "Angular velocity")?, -0.9709, 5e-5)?;
    Ok(())
}

#[test]
fn stepping_rules_show_their_known_energy_behaviour() -> TestResult {
    // Explicit Euler gains energy without bound, semi-implicit Euler keeps it
    // bounded, and RK4 at the same step holds it to a small fraction of a percent.
    let run = |method: f64| -> Result<Frame, Box<dyn Error>> {
        let mut lab = create("time-stepping")?;
        lab.set("method", method)?;
        lab.set("step", STEP_20_MS)?;
        lab.set("start", 60.0)?;
        for _ in 0..300 {
            lab.advance(1.0 / 60.0)?;
        }
        Ok(lab.frame())
    };
    let explicit = run(EXPLICIT)?;
    let error = readout(&explicit, "Energy error")?;
    assert!(error > 50.0, "explicit Euler energy error {error}%");
    // It was released below the top, yet the rule carries it over: the run has stopped.
    assert!(readout(&explicit, "Angle")?.abs() > 180.0);
    assert!(explicit.notice.starts_with("Stopped"));
    let semi_implicit = run(SEMI_IMPLICIT)?;
    let error = readout(&semi_implicit, "Energy error")?;
    assert!(
        error.abs() < 15.0,
        "semi-implicit Euler energy error {error}%"
    );
    assert!(semi_implicit.notice.is_empty());
    let rk4 = run(RK4)?;
    let error = readout(&rk4, "Energy error")?;
    assert!(error.abs() < 0.05, "RK4 energy error {error}%");
    Ok(())
}

#[test]
fn explicit_euler_energy_grows_by_the_closed_form_factor_on_a_small_swing() -> TestResult {
    // For a small swing the angular acceleration is −(g/L) × angle, and one
    // explicit Euler step multiplies the energy by exactly 1 + h² g/L.
    let mut lab = create("time-stepping")?;
    lab.set("start", 5.0)?;
    let before = readout(&lab.frame(), "Energy")?;
    lab.advance(0.02)?;
    let after = readout(&lab.frame(), "Energy")?;
    let factor = 1.0 + 0.02 * 0.02 * G / ROD;
    close(factor, 1.0112, 5e-5)?;
    // 5° is small but not zero: the pendulum departs from the formula by about 0.2% of the gain.
    close(after / before, factor, 5e-5)?;
    Ok(())
}

#[test]
fn halving_the_step_divides_the_error_by_two_or_by_sixteen() -> TestResult {
    let improvement = |method: f64| -> Result<f64, Box<dyn Error>> {
        let mut lab = create("time-stepping")?;
        lab.set("method", method)?;
        lab.set("step", STEP_5_MS)?;
        Ok(readout(
            &lab.frame(),
            "Halving the step divides that error by",
        )?)
    };
    // First-order rules halve their error; the fourth-order rule divides it by 2⁴.
    close(improvement(EXPLICIT)?, 2.0, 0.05)?;
    close(improvement(SEMI_IMPLICIT)?, 2.0, 0.05)?;
    close(improvement(RK4)?, 16.0, 1.0)?;
    // The plotted error of the semi-implicit rule is proportional to the step.
    let mut lab = create("time-stepping")?;
    lab.set("method", SEMI_IMPLICIT)?;
    let errors = curve(&lab.frame(), "step-error", SeriesKind::Model)?;
    assert_eq!(errors.len(), 5);
    for pair in errors.windows(2).take(3) {
        close(pair[1][1] / pair[0][1], pair[1][0] / pair[0][0], 0.05)?;
    }
    Ok(())
}

#[test]
fn semi_implicit_euler_fails_only_past_its_stability_limit() -> TestResult {
    // For a small swing the rule is stable while step × √(g/L) < 2, that is
    // below 0.378 s for this pendulum: 320 ms is inside, 640 ms outside.
    let limit = 2.0 / (G / ROD).sqrt();
    assert!(0.32 < limit && limit < 0.64);
    let run = |step: f64| -> Result<Frame, Box<dyn Error>> {
        let mut lab = create("time-stepping")?;
        lab.set("method", SEMI_IMPLICIT)?;
        lab.set("step", step)?;
        lab.set("start", 10.0)?;
        for _ in 0..600 {
            lab.advance(1.0 / 60.0)?;
        }
        Ok(lab.frame())
    };
    let inside = run(STEP_320_MS)?;
    assert!(readout(&inside, "Angle")?.abs() < 45.0);
    assert!(inside.time > 9.5, "stopped early at {} s", inside.time);
    assert!(inside.notice.is_empty());
    let outside = run(STEP_640_MS)?;
    assert!(outside.notice.starts_with("Stopped"));
    assert!(outside.time < 2.0);
    Ok(())
}
