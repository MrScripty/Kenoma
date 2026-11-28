//! Joint round 19: the relaxed muscles' passive tension in the elbow's
//! balance, against the passive resistance of living elbows beyond full
//! extension (`chen1986`); `reports/joint-round19.md`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::forearm_paths::ForearmPaths;
use biomech_arm::real_elbow::{ElbowDefinition, ElbowOptions, Loads, RealElbow, RelaxedMuscles};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::DVector;

/// Held at their reference angles; the shoulder's flexion stays a
/// coordinate so that the posture can set it (it is not freed in a
/// balance).
const HELD: [&str; 4] = [
    "shoulder_abduction",
    "shoulder_rotation",
    "wrist_flexion",
    "wrist_deviation",
];

/// `chen1986` (the data set of `engin1987`; full text): ten men, seated,
/// the upper arm horizontal, the forearm pronated, relaxed, the elbow
/// forced beyond full extension. The mean moment (N·m) at `a` degrees
/// beyond full extension, and its SD from the fitted coefficients'
/// variances (1.328, 0.0754, 0.00148; covariances not given, so left out:
/// derived), as in `real_elbow_round18`.
fn chen1986(a: f64) -> (f64, f64) {
    let mean = 1.01047 + 0.51007 * a - 0.00187 * a * a + 0.00116 * a * a * a;
    let sd = (1.328 + 0.0754 * a * a + 0.00148 * a.powi(4)).sqrt();
    (mean, sd)
}

/// The posture the elbow is pushed in: the shoulder's flexion (degrees)
/// and the forearm's pronation (degrees).
#[derive(Clone, Copy, Debug)]
struct Posture {
    shoulder_flexion: f64,
    pronation: f64,
}

/// `chen1986`'s posture: the upper arm horizontal, taken as the shoulder
/// flexed 90° (judged: the registry's reading does not say forward or to
/// the side), the forearm pronated, taken as 45° (judged: "pronated" gives
/// no angle).
const CHEN: Posture = Posture {
    shoulder_flexion: 90.0,
    pronation: 45.0,
};

/// Round 18's posture: the arm hanging, the forearm pronated 45°.
const HANGING: Posture = Posture {
    shoulder_flexion: 0.0,
    pronation: 45.0,
};

fn elbow(
    groups: &[&str],
    relaxed: RelaxedMuscles,
    tendon: Tendon,
) -> Result<RealElbow, Box<dyn Error>> {
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    arm.gravity = [0.0; 3];
    let definition: ElbowDefinition = serde_json::from_str(ATLAS_SEATED_ELBOW_JSON)?;
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        definition,
        tendon,
        &ElbowOptions {
            forearm: Some(ForearmPaths::PIVOTED_CONTACT),
            ligament_groups: groups.iter().map(|g| (*g).to_string()).collect(),
            relaxed_muscles: relaxed,
            ..ElbowOptions::default()
        },
    )?)
}

fn pose(elbow: &RealElbow, posture: Posture) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    let rotation = elbow
        .arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?;
    let shoulder = elbow
        .arm
        .coordinate("shoulder_flexion")
        .ok_or("no shoulder_flexion")?;
    q[rotation] = posture.pronation.to_radians();
    q[shoulder] = posture.shoulder_flexion.to_radians();
    Ok(q)
}

/// The flexion (degrees) the free elbow settles at under an extending
/// moment (N·m), relaxed; `None` when nothing holds it. Each balance starts
/// from `start` (the last one found, so that the search follows the curve).
fn reached(
    elbow: &RealElbow,
    start: &DVector<f64>,
    moment: f64,
) -> Result<Option<DVector<f64>>, Box<dyn Error>> {
    let flexion = elbow.coordinates.flexion;
    let loads = Loads {
        coordinate_forces: vec![(flexion, -moment)],
        ..Default::default()
    };
    let mut free = elbow.coordinates.free();
    free.push(flexion);
    Ok(elbow.settle(start, &free, &loads).ok().map(|found| found.q))
}

/// The elbow's moment–angle curve: (degrees beyond straight, N·m), from the
/// moments that find a balance, each from the last.
fn curve(elbow: &RealElbow, posture: Posture) -> Result<Vec<(f64, f64)>, Box<dyn Error>> {
    let flexion = elbow.coordinates.flexion;
    let mut start = pose(elbow, posture)?;
    let mut points = Vec::new();
    for moment in [
        0.0, 0.1, 0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0,
    ] {
        if let Some(q) = reached(elbow, &start, moment)? {
            points.push((-q[flexion].to_degrees(), moment));
            start = q;
        }
    }
    Ok(points)
}

/// The model's moment at `a` degrees beyond straight, read off `points`
/// (linear between them); `None` outside the balanced points.
fn moment_at(points: &[(f64, f64)], a: f64) -> Option<f64> {
    points.windows(2).find_map(|w| {
        let ((a0, m0), (a1, m1)) = (w[0], w[1]);
        (a0 <= a && a <= a1 && a1 > a0).then(|| m0 + (m1 - m0) * (a - a0) / (a1 - a0))
    })
}

/// Joint round 19: with the relaxed muscles' passive tension in the
/// balance (the line model's own fibres, tendons and passive curve), the
/// elbow's resistance beyond full extension lies within `chen1986`'s living
/// arms (mean ± 2 SD) at 5, 10 and 15° beyond straight, in `chen1986`'s
/// posture. This is the two-sided test the round 18 upper bound waited for:
/// the living moment is the muscles', the joint's and the skin's together,
/// and the model now carries the first two (the skin is not modelled).
#[test]
fn the_relaxed_elbow_resists_hyperextension_as_living_arms_do() -> TestResult {
    let points = curve(&elbow(&[], RelaxedMuscles::Passive, Tendon::Rigid)?, CHEN)?;
    println!("beyond straight (deg) | moment (N·m): {points:?}");
    for a in [5.0, 10.0, 15.0] {
        let (mean, sd) = chen1986(a);
        let found = moment_at(&points, a).ok_or(format!("{a}°: no balance"))?;
        println!("{a}°: model {found:.2} N·m | chen1986 {mean:.2} ± {sd:.2}");
        assert!(
            (found - mean).abs() <= 2.0 * sd,
            "{a}°: {found:.2} N·m, living arms {mean:.2} ± {sd:.2}"
        );
    }
    Ok(())
}

/// The survey for the report: the moment–angle curve with and without the
/// relaxed muscles' tension, in `chen1986`'s posture and hanging, with
/// rigid and stretchy tendons, beside `chen1986`; and, at each angle, the
/// muscles that carry the passive moment.
#[test]
#[ignore = "a survey for the report (a few minutes)"]
fn passive_muscles_survey() -> TestResult {
    for (label, relaxed, tendon, posture) in [
        (
            "slack muscles (round 18), chen1986's posture",
            RelaxedMuscles::Slack,
            Tendon::Rigid,
            CHEN,
        ),
        (
            "passive, rigid tendons, chen1986's posture",
            RelaxedMuscles::Passive,
            Tendon::Rigid,
            CHEN,
        ),
        (
            "passive, stretchy tendons, chen1986's posture",
            RelaxedMuscles::Passive,
            Tendon::Stretchy,
            CHEN,
        ),
        (
            "passive, rigid tendons, arm hanging",
            RelaxedMuscles::Passive,
            Tendon::Rigid,
            HANGING,
        ),
    ] {
        let model = elbow(&[], relaxed, tendon)?;
        let points = curve(&model, posture)?;
        println!("{label}:");
        for (a, m) in &points {
            println!("  {a:+7.2}° beyond straight | {m:.2} N·m");
        }
        for a in [0.0, 5.0, 10.0, 15.0] {
            let (mean, sd) = chen1986(a);
            println!(
                "  at {a}°: model {:?} N·m | chen1986 {mean:.2} ± {sd:.2}",
                moment_at(&points, a)
            );
        }
    }
    // Which muscles carry the passive moment about the hinge, the loose
    // coordinates at zero (a rigid hinge reading).
    let model = elbow(&[], RelaxedMuscles::Passive, Tendon::Rigid)?;
    let flexion = model.coordinates.flexion;
    let names: Vec<String> = model
        .arm
        .model
        .muscles()
        .iter()
        .map(|m| m.name.clone())
        .collect();
    for angle in [30.0, 10.0, 0.0, -5.0, -10.0, -15.0] {
        let mut q = pose(&model, CHEN)?;
        q[flexion] = f64::to_radians(angle);
        let tensions = model.passive_tensions(&q)?;
        let mut parts = Vec::new();
        for (index, tension) in tensions.iter().enumerate() {
            let mut one = vec![0.0; tensions.len()];
            one[index] = *tension;
            let applied = model.applied(
                &q,
                &Loads {
                    muscle_tensions: one,
                    ..Default::default()
                },
            )?;
            parts.push((names[index].clone(), *tension, applied[flexion]));
        }
        let total: f64 = parts.iter().map(|p| p.2).sum();
        parts.sort_by(|a, b| a.2.abs().total_cmp(&b.2.abs()).reverse());
        println!("flexion {angle}°: the muscles' passive moment on the hinge {total:+.3} N·m");
        for (name, tension, moment) in parts.iter().take(8) {
            println!("  {name}: {tension:.2} N, {moment:+.3} N·m");
        }
    }
    Ok(())
}
