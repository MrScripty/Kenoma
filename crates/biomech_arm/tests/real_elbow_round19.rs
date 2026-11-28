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

/// Held at their reference angles; the shoulder's flexion and abduction
/// stay coordinates so that the posture can set them (they are not freed
/// in a balance).
const HELD: [&str; 3] = ["shoulder_rotation", "wrist_flexion", "wrist_deviation"];

/// `chen1986` (the data set of `engin1987`; full text, chapter 5): ten men,
/// seated, the upper arm strapped horizontal in the plane 59° from straight
/// ahead towards the side (the shoulder's "maximum laxity"), the forearm
/// pronated "to face the ground", relaxed, the elbow forced beyond the
/// subject's own full extension. The mean moment (N·m) at `a` degrees
/// beyond full extension, and its SD from the fitted coefficients'
/// variances (1.328, 0.0754, 0.00148; covariances not given, so left out:
/// derived), as in `real_elbow_round18`.
fn chen1986(a: f64) -> (f64, f64) {
    let mean = 1.01047 + 0.51007 * a - 0.00187 * a * a + 0.00116 * a * a * a;
    let sd = (1.328 + 0.0754 * a * a + 0.00148 * a.powi(4)).sqrt();
    (mean, sd)
}

/// The posture the elbow is pushed in: the shoulder's flexion and
/// abduction and the forearm's pronation (degrees).
#[derive(Clone, Copy, Debug)]
struct Posture {
    shoulder_flexion: f64,
    shoulder_abduction: f64,
    pronation: f64,
}

/// `chen1986`'s and `wiegner1986`'s posture: the upper arm horizontal,
/// taken as the shoulder flexed 90° (judged: chen1986's plane of elevation
/// lies 59° from straight ahead, which the model's two shoulder
/// coordinates do not give directly; `SIDEWAYS` is the other bound), the
/// forearm pronated, taken as 45° (judged: chen1986 gives no angle;
/// wiegner1986's hand was "semi-pronated").
const CHEN: Posture = Posture {
    shoulder_flexion: 90.0,
    shoulder_abduction: 0.0,
    pronation: 45.0,
};

/// The upper arm horizontal to the side (the other bound of chen1986's
/// plane of elevation).
const SIDEWAYS: Posture = Posture {
    shoulder_flexion: 0.0,
    shoulder_abduction: 90.0,
    pronation: 45.0,
};

/// Round 18's posture: the arm hanging, the forearm pronated 45°.
const HANGING: Posture = Posture {
    shoulder_flexion: 0.0,
    shoulder_abduction: 0.0,
    pronation: 45.0,
};

/// The posture of weightlessness (`mount2003nbp`, `kim2019nbp`: NASA-STD-3000's
/// neutral body posture, the shoulder flexed 36° and abducted about 49°),
/// the forearm pronated 45° (judged).
const NEUTRAL_BODY: Posture = Posture {
    shoulder_flexion: 36.0,
    shoulder_abduction: 49.0,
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
    let flexion = elbow
        .arm
        .coordinate("shoulder_flexion")
        .ok_or("no shoulder_flexion")?;
    let abduction = elbow
        .arm
        .coordinate("shoulder_abduction")
        .ok_or("no shoulder_abduction")?;
    q[rotation] = posture.pronation.to_radians();
    q[flexion] = posture.shoulder_flexion.to_radians();
    q[abduction] = posture.shoulder_abduction.to_radians();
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

/// The relaxed elbow's rest angle (degrees of flexion, no moment) and its
/// stiffness about it (N·m/rad, the least-squares slope of moment against
/// angle over the balances within 30° of rest, as `wiegner1986` read it),
/// in `posture`.
fn rest_and_stiffness(elbow: &RealElbow, posture: Posture) -> Result<(f64, f64), Box<dyn Error>> {
    let flexion = elbow.coordinates.flexion;
    let start = pose(elbow, posture)?;
    let rest = reached(elbow, &start, 0.0)?.ok_or("no rest")?;
    let mut points = vec![(rest[flexion], 0.0)];
    for direction in [1.0, -1.0] {
        let mut from = rest.clone();
        for step in 1..=8 {
            let moment = direction * 0.125 * f64::from(step);
            let Some(q) = reached(elbow, &from, moment)? else {
                break;
            };
            if (q[flexion] - rest[flexion]).abs() > 30f64.to_radians() {
                break;
            }
            points.push((q[flexion], moment));
            from = q;
        }
    }
    // The extending moment (positive) balances a flexing pull: the slope is
    // of the restoring moment, -d(extending moment)/d(flexion).
    let n = points.len() as f64;
    let (ma, mm) = (
        points.iter().map(|p| p.0).sum::<f64>() / n,
        points.iter().map(|p| p.1).sum::<f64>() / n,
    );
    let sxy: f64 = points.iter().map(|p| (p.0 - ma) * (p.1 - mm)).sum();
    let sxx: f64 = points.iter().map(|p| (p.0 - ma).powi(2)).sum();
    Ok((rest[flexion].to_degrees(), -sxy / sxx))
}

/// `wiegner1986` (full text, scanned): 19 healthy adults (11 M, 8 F, 20–78
/// y), seated, the upper arm on a table at shoulder height, the hand
/// semi-pronated, relaxed (triceps EMG watched): the elbow's neutral angle
/// 107 ± 10° between upper arm and forearm, so 73 ± 10° of flexion, and
/// the stiffness about it 0.96 ± 0.40 N·m/rad, linear within ±30°.
const WIEGNER_REST: (f64, f64) = (73.0, 10.0);
const WIEGNER_STIFFNESS: (f64, f64) = (0.96, 0.40);

/// Joint round 19: with the relaxed muscles' passive tension, the elbow
/// with no moment on it rests where relaxed living elbows do, without
/// gravity (`wiegner1986`'s arm lay on a table; mean ± 2 SD).
#[test]
fn the_relaxed_elbow_rests_where_living_elbows_do() -> TestResult {
    let model = elbow(&[], RelaxedMuscles::Passive, Tendon::Rigid)?;
    let (rest, stiffness) = rest_and_stiffness(&model, CHEN)?;
    let (mean, sd) = WIEGNER_REST;
    println!(
        "rest {rest:.1}° of flexion (wiegner1986 {mean} ± {sd}); stiffness {stiffness:.2} N·m/rad"
    );
    assert!((rest - mean).abs() <= 2.0 * sd, "rest {rest:.1}°");
    Ok(())
}

/// Joint round 19: about its rest angle the relaxed elbow is as stiff as
/// relaxed living elbows (`wiegner1986`, mean ± 2 SD; `howell1993`: 1.20 ±
/// 0.17 N·m/rad over the first 50° of extension from neutral, 13 adults,
/// beside it). The muscles' passive curve and their slack lengths set it.
#[test]
fn the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest() -> TestResult {
    let model = elbow(&[], RelaxedMuscles::Passive, Tendon::Rigid)?;
    let (rest, stiffness) = rest_and_stiffness(&model, CHEN)?;
    let (mean, sd) = WIEGNER_STIFFNESS;
    println!("stiffness {stiffness:.2} N·m/rad about {rest:.1}° (wiegner1986 {mean} ± {sd})");
    assert!(
        (stiffness - mean).abs() <= 2.0 * sd,
        "stiffness {stiffness:.2} N·m/rad, living elbows {mean} ± {sd}"
    );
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
        (
            "passive, rigid tendons, upper arm to the side",
            RelaxedMuscles::Passive,
            Tendon::Rigid,
            SIDEWAYS,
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
    // The rest angle and the stiffness about it, beside wiegner1986 and the
    // posture of weightlessness (mount2003nbp: 69° of flexion over six crew;
    // kim2019nbp: 122° between upper arm and forearm, 58° of flexion).
    for (label, tendon, posture) in [
        ("upper arm forward", Tendon::Rigid, CHEN),
        (
            "upper arm forward, stretchy tendons",
            Tendon::Stretchy,
            CHEN,
        ),
        ("upper arm to the side", Tendon::Rigid, SIDEWAYS),
        ("arm hanging", Tendon::Rigid, HANGING),
        ("neutral body posture", Tendon::Rigid, NEUTRAL_BODY),
    ] {
        let (rest, stiffness) =
            rest_and_stiffness(&elbow(&[], RelaxedMuscles::Passive, tendon)?, posture)?;
        println!("{label}: rest {rest:.1}° of flexion, stiffness {stiffness:.2} N·m/rad");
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
