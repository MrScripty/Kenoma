//! Joint round 18: the anterior capsule in the default elbow against the
//! passive resistance of living elbows beyond full extension;
//! `reports/joint-round18.md`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::forearm_paths::ForearmPaths;
use biomech_arm::real_elbow::{ElbowDefinition, ElbowOptions, Loads, RealElbow};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::DVector;

const HELD: [&str; 5] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "wrist_flexion",
    "wrist_deviation",
];

/// `chen1986` (the data set of `engin1987`; full text): ten men, relaxed,
/// the forearm pronated, the elbow forced beyond full extension. The mean
/// moment (N·m) at `a` degrees beyond full extension, and its SD from the
/// fitted coefficients' variances (1.328, 0.0754, 0.00148; covariances not
/// given, so left out: derived).
fn chen1986(a: f64) -> (f64, f64) {
    let mean = 1.01047 + 0.51007 * a - 0.00187 * a * a + 0.00116 * a * a * a;
    let sd = (1.328 + 0.0754 * a * a + 0.00148 * a.powi(4)).sqrt();
    (mean, sd)
}

fn elbow(groups: &[&str]) -> Result<RealElbow, Box<dyn Error>> {
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    arm.gravity = [0.0; 3];
    let definition: ElbowDefinition = serde_json::from_str(ATLAS_SEATED_ELBOW_JSON)?;
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        definition,
        Tendon::Rigid,
        &ElbowOptions {
            forearm: Some(ForearmPaths::PIVOTED_CONTACT),
            ligament_groups: groups.iter().map(|g| (*g).to_string()).collect(),
            ..ElbowOptions::default()
        },
    )?)
}

/// The flexion (degrees) the free elbow settles at under an extending
/// moment (N·m), the forearm pronated 45° (`chen1986`'s forearm was
/// "pronated"; the angle is judged), relaxed;
/// `None` when nothing holds it.
fn reached(elbow: &RealElbow, moment: f64) -> Result<Option<f64>, Box<dyn Error>> {
    let flexion = elbow.coordinates.flexion;
    let rotation = elbow
        .arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?;
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    q[rotation] = 45.0_f64.to_radians();
    let loads = Loads {
        coordinate_forces: vec![(flexion, -moment)],
        ..Default::default()
    };
    let mut free = elbow.coordinates.free();
    free.push(flexion);
    Ok(elbow
        .settle(&q, &free, &loads)
        .ok()
        .map(|found| found.q[flexion].to_degrees()))
}

/// The elbow's moment–angle curve beyond full extension: (degrees beyond
/// straight, N·m), from the moments that find a balance.
fn curve(elbow: &RealElbow) -> Result<Vec<(f64, f64)>, Box<dyn Error>> {
    let mut points = Vec::new();
    for moment in [0.1, 0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0] {
        if let Some(flexion) = reached(elbow, moment)? {
            points.push((-flexion, moment));
        }
    }
    Ok(points)
}

/// The model's moment at `a` degrees beyond straight, read off `points`
/// (linear between them); `None` beyond the last balanced point.
fn moment_at(points: &[(f64, f64)], a: f64) -> Option<f64> {
    if points.first().is_some_and(|p| a <= p.0) {
        return Some(0.0);
    }
    points.windows(2).find_map(|w| {
        let ((a0, m0), (a1, m1)) = (w[0], w[1]);
        (a0 <= a && a <= a1 && a1 > a0).then(|| m0 + (m1 - m0) * (a - a0) / (a1 - a0))
    })
}

/// Joint round 18: with the anterior capsule in the default elbow, the
/// joint's own structures (the olecranon's stop, the capsule, the
/// ligaments) resist hyperextension no more than the whole living arm
/// does, muscles and skin included (`chen1986`'s mean + 2 SD at 5, 10 and
/// 15° beyond straight). Like for like as an upper bound only: the model's
/// relaxed muscles carry no passive tension in this settle. The report
/// gives the shortfall.
#[test]
fn the_elbows_own_structures_resist_hyperextension_no_more_than_living_arms() -> TestResult {
    let points = curve(&elbow(&[])?)?;
    println!("beyond straight (deg) | moment (N·m): {points:?}");
    for a in [5.0, 10.0, 15.0] {
        let (mean, sd) = chen1986(a);
        let found = moment_at(&points, a);
        println!("{a}°: model {found:?} N·m | chen1986 {mean:.2} ± {sd:.2}");
        if let Some(found) = found {
            assert!(
                found <= mean + 2.0 * sd,
                "{a}°: {found:.2} N·m, living arms {mean:.2} ± {sd:.2}"
            );
        }
    }
    Ok(())
}

/// The survey for the report: the moment–angle curve beyond straight with
/// the default elbow (stop and anterior capsule), with the anterior capsule
/// replaced by its lead's stiffer modulus (`capsule_lead`), and with the
/// posterior capsule added (`capsule`), beside `chen1986`.
#[test]
#[ignore = "a survey for the report (about a minute)"]
fn passive_hyperextension_survey() -> TestResult {
    for (label, groups) in [
        ("default (stop + anterior capsule)", vec![]),
        ("+ posterior capsule", vec!["capsule"]),
        ("capsule_lead (17.7 MPa) in its place", vec!["capsule_lead"]),
    ] {
        let points = curve(&elbow(&groups)?)?;
        println!("{label}:");
        for (a, m) in &points {
            println!("  {a:+6.2}° beyond straight | {m:.2} N·m");
        }
        for a in [0.0, 5.0, 10.0, 15.0] {
            let (mean, sd) = chen1986(a);
            println!(
                "  at {a}°: model {:?} N·m | chen1986 {mean:.2} ± {sd:.2}",
                moment_at(&points, a)
            );
        }
    }
    Ok(())
}
