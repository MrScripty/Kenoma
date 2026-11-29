//! Labs of the chapters on the tissue's inertia, its damping and its energy
//! ledger: each chapter's worked example read back through its lab, and each
//! lab checked against an independent result (a conservation law, the
//! damping law's own ratio, or the closing of the ledger).

use std::error::Error;

use biomech_labs::create;
use biomech_labs::view::Frame;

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

/// Runs `name` with the given control values to the end of its run, as the
/// viewer's Play does, and returns the last frame.
fn run(name: &str, controls: &[(&str, f64)]) -> Result<Frame, Box<dyn Error>> {
    let mut lab = create(name)?;
    for (control, value) in controls {
        lab.set(control, *value)?;
    }
    let frame_seconds = lab.describe().frame_seconds;
    // Far more frames than any run needs; the lab stops itself at its end.
    for _ in 0..6 * 200 {
        lab.advance(frame_seconds)?;
    }
    let frame = lab.frame();
    if frame.notice.starts_with("Stopped") {
        return Err(frame.notice.into());
    }
    Ok(frame)
}

/// Indices of the integrators in each lab's choice control.
const WOBBLE_TRAPEZOIDAL: f64 = 1.0;
const WOBBLE_NO_INERTIA: f64 = 4.0;
const DAMPED_EULER: f64 = 0.0;
const DAMPED_TRAPEZOIDAL: f64 = 1.0;
const DAMPED_BOSSAK_05: f64 = 2.0;
const LEDGER_EULER: f64 = 1.0;
/// Indices of the time steps: 2.5, 5 and 10 ms.
const STEP_2_5: f64 = 0.0;
const STEP_5: f64 = 1.0;
const STEP_10: f64 = 2.0;

/// Prints every readout of every combination, for the chapters' tables:
/// `cargo test --release -p biomech_labs --test dynamics -- --ignored --nocapture`.
#[test]
#[ignore = "prints the chapters' tables; slow in the dev profile"]
fn print_the_tables() -> TestResult {
    let show = |title: &str, frame: &Frame| {
        println!("{title}");
        for r in &frame.readouts {
            println!("    {}: {:.6} {}", r.label, r.value, r.unit);
        }
    };
    for rule in 0..5 {
        for step in [STEP_2_5, STEP_5, STEP_10] {
            let frame = run("tissue-wobble", &[("rule", rule as f64), ("step", step)])?;
            show(&format!("tissue-wobble rule {rule} step {step}"), &frame);
        }
    }
    for rule in 0..4 {
        for step in [STEP_2_5, STEP_5, STEP_10] {
            for viscosity in [0.0, 20.0, 40.0] {
                let frame = run(
                    "damped-wobble",
                    &[
                        ("rule", rule as f64),
                        ("step", step),
                        ("viscosity", viscosity),
                    ],
                )?;
                show(
                    &format!("damped-wobble rule {rule} step {step} η {viscosity}"),
                    &frame,
                );
            }
        }
    }
    for rule in 0..4 {
        for step in [STEP_2_5, STEP_5] {
            for viscosity in [0.0, 20.0] {
                let frame = run(
                    "energy-ledger",
                    &[
                        ("rule", rule as f64),
                        ("step", step),
                        ("viscosity", viscosity),
                    ],
                )?;
                show(
                    &format!("energy-ledger rule {rule} step {step} η {viscosity}"),
                    &frame,
                );
            }
        }
    }
    Ok(())
}

// ------------------------------------------------------------ the wobble

#[test]
fn tissue_wobble_lab_reproduces_the_worked_example() -> TestResult {
    // Backward Euler at 5 ms, the default: the 40 mm block keeps about 0.36
    // of its wobble's amplitude a period, with a period near 99 ms.
    let frame = run("tissue-wobble", &[])?;
    let (period, kept) = (
        readout(&frame, "Period")?,
        readout(&frame, "Amplitude kept per period")?,
    );
    close(period, 99.4, 0.5)?;
    close(kept, 0.363, 0.01)?;
    // The closed form: one step divides the energy by 1 + (ωΔt)², so the
    // amplitude by its square root, at the mode's frequency, which the
    // trapezoidal rule (no damping of its own) shows.
    let trapezoid = run(
        "tissue-wobble",
        &[("rule", WOBBLE_TRAPEZOIDAL), ("step", STEP_5)],
    )?;
    let omega = 2.0 * std::f64::consts::PI * readout(&trapezoid, "Frequency")?;
    let dt: f64 = 0.005;
    let per_step = 1.0 / (1.0 + (omega * dt).powi(2)).sqrt();
    close(kept, per_step.powf(period * 1e-3 / dt), 0.01)?;
    Ok(())
}

#[test]
fn without_damping_the_trapezoidal_rule_keeps_the_wobble_and_a_massless_block_never_rings(
) -> TestResult {
    // A conservation law: the trapezoidal rule keeps a linear spring's
    // energy exactly, so on the block, which is nearly linear at these
    // millimetres, it keeps the wobble.
    let frame = run(
        "tissue-wobble",
        &[("rule", WOBBLE_TRAPEZOIDAL), ("step", STEP_2_5)],
    )?;
    assert!(readout(&frame, "Amplitude kept per period")? > 0.98);
    assert!(readout(&frame, "Energy left, share of the start")? > 0.98);
    // The tissue without mass balances at every step: let go, it is at rest
    // in its unbent shape at once.
    let still = run("tissue-wobble", &[("rule", WOBBLE_NO_INERTIA)])?;
    assert!(readout(&still, "Top's movement from rest")?.abs() < 1e-4);
    assert!(still.readouts.iter().all(|r| r.label != "Period"));
    Ok(())
}

// ------------------------------------------------------------ damping

#[test]
fn damped_wobble_lab_reproduces_the_worked_example() -> TestResult {
    // Bossak ρ∞ = 0.5 at 5 ms with η = 20 Pa·s (R14c; 25 Pa·s before, which
    // kept 0.302 a period at ζ 0.187 and 12.43 Hz): about 0.38 kept a
    // period, a damping ratio near 0.15.
    let frame = run("damped-wobble", &[])?;
    close(readout(&frame, "Amplitude kept per period")?, 0.383, 0.01)?;
    close(readout(&frame, "Damping ratio ζ, measured")?, 0.151, 0.01)?;
    close(readout(&frame, "Frequency")?, 12.51, 0.1)?;
    Ok(())
}

#[test]
fn the_damping_is_the_law_s_whatever_the_step_except_under_backward_euler() -> TestResult {
    // Against the law's own ratio ζ = ηω/(2μ) at the measured frequency.
    for rule in [DAMPED_TRAPEZOIDAL, DAMPED_BOSSAK_05] {
        for step in [STEP_2_5, STEP_5] {
            let frame = run("damped-wobble", &[("rule", rule), ("step", step)])?;
            close(
                readout(&frame, "Damping ratio ζ, measured")?,
                readout(&frame, "Damping ratio ζ, the law's ηω/2μ")?,
                0.005,
            )?;
        }
    }
    // Backward Euler adds its own loss to the material's.
    let euler = run("damped-wobble", &[("rule", DAMPED_EULER), ("step", STEP_5)])?;
    assert!(
        readout(&euler, "Damping ratio ζ, measured")?
            > readout(&euler, "Damping ratio ζ, the law's ηω/2μ")? + 0.1
    );
    Ok(())
}

// ------------------------------------------------------------ the ledger

#[test]
fn energy_ledger_lab_reproduces_the_worked_example() -> TestResult {
    // The trapezoidal rule at 2.5 ms, no damping: the carriage's 11.9 mJ is
    // all still in the block as kinetic and stored energy.
    let frame = run("energy-ledger", &[])?;
    let work = readout(&frame, "Work done by the carriage")?;
    close(work, 11.95, 0.02)?;
    close(readout(&frame, "Kinetic energy now")?, 10.53, 0.02)?;
    close(readout(&frame, "Stored energy now")?, 1.38, 0.02)?;
    assert!(readout(&frame, "Lost by the integrator")? < 0.01 * work);
    Ok(())
}

#[test]
fn the_ledger_closes_and_shows_who_took_the_energy() -> TestResult {
    // The books close: work in = kinetic + stored + viscous + numerical,
    // to the Newton tolerance, for every rule.
    let books = |frame: &Frame| -> Result<f64, String> {
        Ok(readout(frame, "Work done by the carriage")?
            - readout(frame, "Kinetic energy now")?
            - readout(frame, "Stored energy now")?
            - readout(frame, "Dissipated by the viscosity")?
            - readout(frame, "Lost by the integrator")?)
    };
    let euler = run("energy-ledger", &[("rule", LEDGER_EULER)])?;
    let work = readout(&euler, "Work done by the carriage")?;
    close(books(&euler)?, 0.0, 1e-6 * work)?;
    assert!(readout(&euler, "Lost by the integrator")? > 0.9 * work);
    let damped = run("energy-ledger", &[("viscosity", 20.0)])?;
    let work = readout(&damped, "Work done by the carriage")?;
    close(books(&damped)?, 0.0, 1e-6 * work)?;
    assert!(readout(&damped, "Dissipated by the viscosity")? > 0.99 * work);
    Ok(())
}
