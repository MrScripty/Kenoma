//! Tendon friction in motion (line-model round 2, wrist; R18g): the
//! option wired into the model's evaluation (`Model::with_sheath_friction`,
//! `TendonFriction::in_motion`). Off it changes nothing, bit for bit; on, it
//! is measured in the 2 kg curl and in wrist motions with a held weight.
//!
//! `TENDON_FRICTION=on` (or `on:SCALE`, the coefficients times SCALE)
//! turns it on in the motions of `atlas_lift.rs`'s kind run here; unset, the
//! tests run both and compare.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::integrate::{tr_bdf2, Tolerance};
use biomech::model::{Model, ModelError, PathMemo, Tendon};
use biomech::task::{Target, Tracking};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tendon_friction::TendonFriction;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::TestResult;
use nalgebra::DVector;

const LOAD: f64 = 2.0;
const ALL: [&str; 7] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "elbow_flexion",
    "forearm_pronation",
    "wrist_flexion",
    "wrist_deviation",
];

/// What one tracked motion did.
#[derive(Debug, Clone, Copy)]
struct Outcome {
    /// Largest distance from the target motion over every free
    /// coordinate, in degrees.
    stray: f64,
    /// Work done by the active fibres, in joules.
    work: f64,
    /// Heat in the sheaths, in joules.
    friction: f64,
    /// Heat in the joints' damping, in joules.
    damping: f64,
    /// Mechanical energy gained, in joules.
    gained: f64,
    /// Largest excitation asked for.
    peak_excitation: f64,
    steps: usize,
    seconds: f64,
}

/// The arm with every coordinate but `free` held at its atlas angle, a
/// weight at the grip, and `friction` in its evaluation.
fn model(free: &[&str], friction: TendonFriction) -> Result<Model, Box<dyn Error>> {
    let held: Vec<&str> = ALL.iter().copied().filter(|c| !free.contains(c)).collect();
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let definition = definition.holding(&held).carrying("grip", LOAD)?;
    let arm = Arm::assemble(definition, Tendon::Rigid)?;
    assert_eq!(arm.coordinates.len(), free.len());
    let in_motion = friction.in_motion(&arm)?;
    Ok(arm
        .model
        .with_damping(DVector::from_element(free.len(), 0.2))?
        .with_sheath_friction(in_motion)?)
}

/// Tracks a minimum-jerk motion from `from` to `to` (degrees) over
/// `duration` seconds and holds it half a second, as `atlas_lift.rs` does.
fn motion(
    model: &Model,
    from: &[f64],
    to: &[f64],
    duration: f64,
) -> Result<Outcome, Box<dyn Error>> {
    let radians = |values: &[f64]| {
        DVector::from_iterator(values.len(), values.iter().map(|v| v.to_radians()))
    };
    let (from, to) = (radians(from), radians(to));
    let n_q = from.len();
    let tracking = Tracking::critically_damped(20.0, 0.02).with_tendons_as_stretched();
    let count = model.muscles().len();
    let resting = vec![0.02; count];
    let guess = model.pack(&from, &DVector::zeros(n_q), &resting, &[])?;
    let still = Target::hold(from.clone());
    let holding = model
        .track_ahead(&guess, &still, &still, tracking)?
        .wanted_activations;
    let start = model.pack(&from, &DVector::zeros(n_q), &holding, &[])?;
    let n = start.len();
    let mut augmented = DVector::zeros(n + 3);
    augmented.rows_mut(0, n).copy_from(&start);
    let mut peak_excitation: f64 = 0.0;
    let mut paths = PathMemo::new(model);
    let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let state = y.rows(0, n).into_owned();
        let target = Target::minimum_jerk(&from, &to, duration, t);
        let ahead = Target::minimum_jerk(&from, &to, duration, t + tracking.activation_horizon);
        let command = paths.track_ahead(&state, &target, &ahead, tracking)?;
        peak_excitation = command
            .excitations
            .iter()
            .fold(peak_excitation, |a, &b| a.max(b));
        let evaluation = paths.evaluate(&state, &command.excitations)?;
        let mut dy = DVector::zeros(n + 3);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.active_power;
        dy[n + 1] = evaluation.damping_power;
        dy[n + 2] = evaluation.friction_dissipation;
        Ok(dy)
    };
    let mut stray: f64 = 0.0;
    let mut observe = |t: f64, y: &DVector<f64>| {
        let target = Target::minimum_jerk(&from, &to, duration, t);
        for i in 0..n_q {
            stray = stray.max((y[i] - target.q[i]).abs());
        }
    };
    let tolerance = Tolerance {
        absolute: 1e-8,
        relative: 1e-8,
    };
    let started = std::time::Instant::now();
    let (end, done) = tr_bdf2(
        &mut derivative,
        0.0,
        duration + 0.5,
        &augmented,
        tolerance,
        &mut observe,
    )?;
    let seconds = started.elapsed().as_secs_f64();
    let before = model.energy(&start)?;
    let after = model.energy(&end.rows(0, n).into_owned())?;
    Ok(Outcome {
        stray: stray.to_degrees(),
        work: end[n],
        damping: end[n + 1],
        friction: end[n + 2],
        gained: after.total() - before.total(),
        peak_excitation,
        steps: done.accepted_steps,
        seconds,
    })
}

/// Friction asked for by `TENDON_FRICTION` (`on` or `on:SCALE`), on at the
/// definition's coefficients if unset.
fn asked() -> TendonFriction {
    match std::env::var("TENDON_FRICTION").ok().as_deref() {
        Some("off") => TendonFriction::default(),
        Some(text) => match text.split_once(':') {
            Some(("on", scale)) => TendonFriction {
                enabled: true,
                scale: scale.parse().unwrap_or(1.0),
            },
            _ => TendonFriction::on(),
        },
        None => TendonFriction::on(),
    }
}

/// Runs the motion off and with friction, prints both, checks the energy
/// adds up in each and returns them.
fn compare(
    name: &str,
    free: &[&str],
    from: &[f64],
    to: &[f64],
    duration: f64,
) -> Result<(Outcome, Outcome), Box<dyn Error>> {
    let off = motion(&model(free, TendonFriction::default())?, from, to, duration)?;
    let on = motion(&model(free, asked())?, from, to, duration)?;
    println!("{name}: off | on");
    println!("  stray {:.4}° | {:.4}°", off.stray, on.stray);
    println!(
        "  fibre work {:.4} J | {:.4} J ({:+.2} %)",
        off.work,
        on.work,
        100.0 * (on.work / off.work - 1.0)
    );
    println!("  sheath heat {:.5} J | {:.5} J", off.friction, on.friction);
    println!(
        "  damping {:.5} J | {:.5} J; gained {:.4} J | {:.4} J",
        off.damping, on.damping, off.gained, on.gained
    );
    println!(
        "  peak excitation {:.4} | {:.4}",
        off.peak_excitation, on.peak_excitation
    );
    println!(
        "  {} steps in {:.2} s | {} steps in {:.2} s",
        off.steps, off.seconds, on.steps, on.seconds
    );
    for outcome in [off, on] {
        let balance = outcome.gained - (outcome.work - outcome.damping - outcome.friction);
        assert!(
            balance.abs() < 1e-4 * outcome.work.abs().max(0.1),
            "{name}: energy out by {balance} J"
        );
        assert!(outcome.friction >= -1e-9, "{name}: friction gave energy");
    }
    assert_eq!(off.friction, 0.0);
    Ok((off, on))
}

#[test]
fn off_the_evaluation_is_unchanged_bit_for_bit() -> TestResult {
    // A model given no friction, and a model with friction whose tendons
    // are not sliding, evaluate exactly as the frictionless model does.
    let free = ["elbow_flexion", "wrist_flexion", "wrist_deviation"];
    let plain = model(&free, TendonFriction::default())?;
    let rubbing = model(&free, TendonFriction::on())?;
    assert!(plain.sheath_friction().is_none());
    let count = plain.muscles().len();
    let q = DVector::from_vec(vec![1.2, -0.3, 0.1]);
    let activations: Vec<f64> = (0..count)
        .map(|i| 0.05 + 0.9 * (i as f64) / (count as f64))
        .collect();
    let still = plain.pack(&q, &DVector::zeros(3), &activations, &[])?;
    let excitations = vec![0.3; count];
    let a = plain.evaluate(&still, &excitations)?;
    let b = rubbing.evaluate(&still, &excitations)?;
    assert_eq!(a.derivative, b.derivative);
    assert_eq!(a.muscle_joint_forces, b.muscle_joint_forces);
    assert_eq!(b.friction_dissipation, 0.0);
    // Moving, with friction off, nothing differs from before either: the
    // evaluation with `None` is the frictionless code path.
    let moving = plain.pack(
        &q,
        &DVector::from_vec(vec![0.5, 2.0, -1.0]),
        &activations,
        &[],
    )?;
    let again = plain.clone().with_sheath_friction(None)?;
    let c = plain.evaluate(&moving, &excitations)?;
    let d = again.evaluate(&moving, &excitations)?;
    assert_eq!(c.derivative, d.derivative);
    // Moving with friction on, the wrist's joint forces change and the
    // sheaths turn work into heat.
    let e = rubbing.evaluate(&moving, &excitations)?;
    assert_ne!(c.muscle_joint_forces[1], e.muscle_joint_forces[1]);
    assert!(e.friction_dissipation > 0.0);
    Ok(())
}

#[test]
fn friction_in_the_two_kilogram_curl() -> TestResult {
    // The curl of atlas_lift.rs (rigid tendons): every joint but the elbow
    // held. No sheathed surface lies before the elbow on any path, and
    // with the wrist held the tension lost in the sheaths acts within the
    // forearm and hand: the curl is unchanged.
    let (off, on) = compare(
        "2 kg curl, elbow 20° to 110° in 1 s",
        &["elbow_flexion"],
        &[20.0],
        &[110.0],
        1.0,
    )?;
    println!(
        "  stray difference {:.3e}°, sheath heat {:.3e} J",
        on.stray - off.stray,
        on.friction
    );
    assert!(on.friction.abs() < 1e-9);
    // Equal up to rounding. The sheaths' forces cancel within the forearm
    // and hand only to rounding (heat -1.1e-18 J since carpus round 3), and
    // that can change the adaptive step sequence by one step (703 against
    // 704), which moves the stray by 1.4e-6°. The bound is 1e-5°: a
    // thousandth of the stray itself, and five orders below what friction
    // does in the wrist's motions (0.7 to 1.4°). Before carpus round 3 the
    // two runs happened to take the same steps and the bound was 1e-6°.
    assert!((on.stray - off.stray).abs() < 1e-5);
    Ok(())
}

#[test]
fn friction_in_wrist_motions_with_a_held_weight() -> TestResult {
    // Elbow tracked at 90°, forearm as the atlas draws it (supinated), a
    // 2 kg weight at the grip. The wrist is flexed against the weight's
    // pull and extended back, and deviated, each in 0.6 s.
    let free = ["elbow_flexion", "wrist_flexion"];
    let (off, on) = compare(
        "wrist flexion 40° extension to 40° flexion",
        &free,
        &[90.0, -40.0],
        &[90.0, 40.0],
        0.6,
    )?;
    assert!(on.friction > 0.0 && on.work > off.work);
    let (_, back) = compare(
        "wrist extension 40° flexion to 40° extension",
        &free,
        &[90.0, 40.0],
        &[90.0, -40.0],
        0.6,
    )?;
    assert!(back.friction > 0.0);
    let deviation = ["elbow_flexion", "wrist_deviation"];
    let (_, ulnar) = compare(
        "wrist deviation 15° radial to 25° ulnar",
        &deviation,
        &[90.0, -15.0],
        &[90.0, 25.0],
        0.6,
    )?;
    assert!(ulnar.friction > 0.0);
    Ok(())
}
