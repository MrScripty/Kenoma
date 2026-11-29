//! The tendon friction option (R18g; `biomech_arm::tendon_friction`): off,
//! nothing changes; on, what it changes in the wrist's and the grip's
//! strength.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tendon_friction::TendonFriction;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::{pose, TestResult};
use nalgebra::DVector;

/// The largest moment each way about `coordinate`, every muscle fully
/// active, with each muscle's joint forces as `friction` gives them for
/// the muscle shortening (`direction` +1) or lengthening (−1).
fn strength(
    arm: &Arm,
    friction: TendonFriction,
    coordinate: &str,
    q: &DVector<f64>,
    direction: f64,
) -> Result<(f64, f64), Box<dyn Error>> {
    let index = arm.coordinate(coordinate).ok_or("no coordinate")?;
    let (mut positive, mut negative) = (0.0, 0.0);
    for muscle in arm.model.muscles() {
        let path = muscle.path.state(arm.model.skeleton(), q)?;
        let force = muscle
            .parameters
            .equilibrium(path.length, 0.0, 1.0)
            .map_err(|error| format!("{}: {error}", muscle.name))?
            .tendon_force;
        let arms = friction.moment_arms(arm, &muscle.name, q, direction)?;
        let moment = arms[index] * force;
        if moment > 0.0 {
            positive += moment;
        } else {
            negative -= moment;
        }
    }
    Ok((positive, negative))
}

#[test]
fn off_the_option_changes_nothing() -> TestResult {
    let arm = Arm::atlas(Tendon::Rigid)?;
    for angles in [
        vec![("elbow_flexion", 90.0)],
        vec![
            ("elbow_flexion", 30.0),
            ("wrist_flexion", -50.0),
            ("forearm_pronation", 40.0),
        ],
    ] {
        let q = pose(&arm, &angles)?;
        for muscle in arm.model.muscles() {
            let plain = muscle.path.state(arm.model.skeleton(), &q)?.moment_arms;
            for direction in [1.0, -1.0] {
                let off =
                    TendonFriction::default().moment_arms(&arm, &muscle.name, &q, direction)?;
                assert_eq!(off, plain, "{}", muscle.name);
            }
        }
    }
    Ok(())
}

#[test]
fn friction_in_the_wrist_sheaths_changes_wrist_strength_by_a_few_per_cent() -> TestResult {
    // R18g section 5: e^(μθ) − 1 is 2.3 to 4.6 per cent at μ 0.03 over
    // the turns the wrist's tendons make; a shortening muscle is weaker,
    // a lengthening one stronger, at the joints beyond its sheaths.
    let arm = Arm::atlas(Tendon::Rigid)?;
    println!("wrist flexion: direction | frictionless N·m | shortening | lengthening | change shortening, lengthening");
    for wrist in [-45.0, 0.0, 45.0] {
        let q = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", wrist)])?;
        let plain = strength(&arm, TendonFriction::default(), "wrist_flexion", &q, 1.0)?;
        let shortening = strength(&arm, TendonFriction::on(), "wrist_flexion", &q, 1.0)?;
        let lengthening = strength(&arm, TendonFriction::on(), "wrist_flexion", &q, -1.0)?;
        for (name, a, s, l) in [
            ("flexion", plain.0, shortening.0, lengthening.0),
            ("extension", plain.1, shortening.1, lengthening.1),
        ] {
            let (down, up) = (s / a - 1.0, l / a - 1.0);
            println!(
                "{wrist:.0}°: {name} | {a:.2} | {s:.2} | {l:.2} | {:+.1} %, {:+.1} %",
                100.0 * down,
                100.0 * up
            );
            assert!(s < a && a < l, "{name} at {wrist}°");
            assert!(
                down > -0.06 && up < 0.06,
                "{name} at {wrist}°: {down:+.3}, {up:+.3}"
            );
        }
    }
    // The elbow, crossed by no sheathed surface before it, is untouched.
    let q = pose(&arm, &[("elbow_flexion", 90.0)])?;
    let plain = strength(&arm, TendonFriction::default(), "elbow_flexion", &q, 1.0)?;
    let on = strength(&arm, TendonFriction::on(), "elbow_flexion", &q, 1.0)?;
    // Equal but for the rounding of the last bit: the option's moment arms
    // are reckoned by another sequence of operations (one unit in the last
    // place of 61.5 N·m with the elbow muscles at their measured shares,
    // tissue round 14; exactly equal before).
    assert!(
        (plain.0 - on.0).abs() <= 1e-12 * plain.0 && (plain.1 - on.1).abs() <= 1e-12 * plain.1,
        "{plain:?} against {on:?}"
    );
    Ok(())
}

#[test]
fn friction_at_the_knuckles_changes_grip_strength() -> TestResult {
    // With the grasp: the flexors' sheaths at the wrist and their pulleys
    // at the knuckles (μ 0.03) both lie before the fingers.
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let arm = Arm::assemble(definition.with_grasp()?, Tendon::Rigid)?;
    let grasp = arm.coordinate("grasp").ok_or("no grasp")?;
    let mut q = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", -30.0)])?;
    q[grasp] = 61.0_f64.to_radians();
    let plain = strength(&arm, TendonFriction::default(), "grasp", &q, 1.0)?.0;
    let shortening = strength(&arm, TendonFriction::on(), "grasp", &q, 1.0)?.0;
    let lengthening = strength(&arm, TendonFriction::on(), "grasp", &q, -1.0)?.0;
    println!(
        "closing the grasp: {plain:.3} N·m frictionless, {shortening:.3} shortening ({:+.1} %), {lengthening:.3} lengthening ({:+.1} %)",
        100.0 * (shortening / plain - 1.0),
        100.0 * (lengthening / plain - 1.0)
    );
    assert!(shortening < plain && plain < lengthening);
    Ok(())
}
