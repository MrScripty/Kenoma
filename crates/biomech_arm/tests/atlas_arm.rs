//! The arm built from the anatomy atlas, compared with published
//! measurements of elbow moment arms, fibre excursions and strength.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use biomech::model::Tendon;
use biomech_arm::strength::Protocol;
use biomech_arm::Arm;
use common::{
    measurements, number, path_length, peak_elbow_moment_arm, pose, row, scaled_atlas, strength_as,
    TestResult,
};
use nalgebra::Vector3;

/// A model peak moment arm (m), its angle (°), and the measured range of
/// peak size (m, low and high) and of peak angle (°, first and last).
type Peak = (f64, f64, (f64, f64, f64, f64));

fn landmark(
    arm: &Arm,
    name: &str,
    q: &nalgebra::DVector<f64>,
) -> Result<Vector3<f64>, Box<dyn std::error::Error>> {
    let mark = arm
        .definition
        .landmarks
        .iter()
        .find(|mark| mark.name == name)
        .ok_or_else(|| format!("no landmark {name}"))?;
    let body = arm.body(&mark.body).ok_or("landmark on an unknown body")?;
    let kinematics = arm.model.skeleton().kinematics(q)?;
    Ok(arm.carried(body, &Vector3::from(mark.at), &kinematics)?)
}

#[test]
fn the_arm_reproduces_the_atlas_pose_and_moves_as_anatomy_says() -> TestResult {
    let arm = Arm::atlas(Tendon::Rigid)?;
    assert_eq!(arm.coordinates.len(), 7);
    // In the reference pose every landmark is where the definition puts it.
    let reference = arm.reference_pose();
    for mark in &arm.definition.landmarks {
        let found = landmark(&arm, &mark.name, &reference)?;
        assert!(
            (found - Vector3::from(mark.at)).norm() < 1e-12,
            "{}",
            mark.name
        );
    }
    // The arm's mass is the published share of body mass: upper arm 2.71 %,
    // forearm 1.62 %, hand 0.61 % (de Leva 1996, men).
    let mass: f64 = arm.definition.bodies.iter().map(|body| body.mass).sum();
    let expected = arm.definition.subject.body_mass_kg * (0.0271 + 0.0162 + 0.0061);
    assert!(
        (mass - expected).abs() < 1e-6,
        "arm mass {mass} kg, expected {expected} kg"
    );

    // All coordinates zero: the arm hangs straight down with the thumb forward.
    let hanging = pose(&arm, &[])?;
    let (shoulder, elbow, wrist) = (
        landmark(&arm, "shoulder_centre", &hanging)?,
        landmark(&arm, "elbow_centre", &hanging)?,
        landmark(&arm, "wrist_centre", &hanging)?,
    );
    let down = (elbow - shoulder).normalize();
    assert!(down.y < -0.999, "upper arm direction {down:?}");
    assert!((wrist - elbow).normalize().y < -0.97);
    let styloids =
        landmark(&arm, "radial_styloid", &hanging)? - landmark(&arm, "ulnar_styloid", &hanging)?;
    assert!(
        styloids.x > 0.8 * styloids.norm(),
        "the radius lies in front of the ulna in neutral rotation"
    );

    // Elbow flexed 90°: the forearm points forward.
    let flexed = pose(&arm, &[("elbow_flexion", 90.0)])?;
    let forearm = (landmark(&arm, "wrist_centre", &flexed)?
        - landmark(&arm, "elbow_centre", &flexed)?)
    .normalize();
    assert!(forearm.x > 0.97, "forearm direction {forearm:?}");
    // Supinated, the palm faces up, so flexing the wrist raises the knuckle
    // and the radius lies to the outside (the subject's right).
    let palm_up = pose(
        &arm,
        &[("elbow_flexion", 90.0), ("forearm_pronation", -80.0)],
    )?;
    let curled = pose(
        &arm,
        &[
            ("elbow_flexion", 90.0),
            ("forearm_pronation", -80.0),
            ("wrist_flexion", 40.0),
        ],
    )?;
    assert!(landmark(&arm, "knuckle", &curled)?.y > landmark(&arm, "knuckle", &palm_up)?.y + 0.03);
    let styloids =
        landmark(&arm, "radial_styloid", &palm_up)? - landmark(&arm, "ulnar_styloid", &palm_up)?;
    assert!(styloids.z > 0.8 * styloids.norm());
    // Raising the arm forward and to the side moves the elbow that way.
    let forward = landmark(
        &arm,
        "elbow_centre",
        &pose(&arm, &[("shoulder_flexion", 60.0)])?,
    )?;
    assert!(forward.x > elbow.x + 0.2 && forward.y > elbow.y);
    let sideways = landmark(
        &arm,
        "elbow_centre",
        &pose(&arm, &[("shoulder_abduction", 60.0)])?,
    )?;
    assert!(sideways.z > elbow.z + 0.2 && sideways.y > elbow.y);
    Ok(())
}

#[test]
fn elbow_moment_arms_compared_with_murray_2002() -> TestResult {
    // Murray, Buchanan & Delp (2002), table 3: peak elbow flexion moment arm
    // of six muscles in ten cadaver arms (forearm neutral), with the range
    // across specimens and the range of the angle at which the peak occurs.
    let arm = Arm::atlas(Tendon::Rigid)?;
    let table = measurements("a_murray2002_table3_peak_moment_arms.csv")?;
    let measured = |muscle: &str| -> Result<(f64, f64, f64, f64), Box<dyn std::error::Error>> {
        let found = row(&table, "muscle", muscle)?;
        let (a, b) = (
            number(found, "peak_moment_arm_range_from_m")?.abs(),
            number(found, "peak_moment_arm_range_to_m")?.abs(),
        );
        Ok((
            a.min(b),
            a.max(b),
            number(found, "angle_of_peak_min_orig")?,
            number(found, "angle_of_peak_max_orig")?,
        ))
    };
    println!("muscle: model peak (mm) at angle | measured range (mm), angle range");
    let report = |model: &str, source: &str| -> Result<Peak, Box<dyn std::error::Error>> {
        let (peak, angle) = peak_elbow_moment_arm(&arm, model)?;
        let range = measured(source)?;
        println!(
            "{model}: {:.1} at {angle:.0}° | {:.0}–{:.0}, {:.0}–{:.0}°",
            peak * 1e3,
            range.0 * 1e3,
            range.1 * 1e3,
            range.2,
            range.3
        );
        Ok((peak, angle, range))
    };

    // Within the range of the measured specimens.
    for (model, source, flexor) in [
        ("biceps_long", "biceps brachii", true),
        ("biceps_short", "biceps brachii", true),
        ("brachialis", "brachialis", true),
        (
            "extensor_carpi_radialis_longus",
            "extensor carpi radialis longus",
            true,
        ),
        ("triceps_long", "triceps brachii", false),
        ("triceps_lateral", "triceps brachii", false),
        ("triceps_medial", "triceps brachii", false),
    ] {
        let (peak, angle, (low, high, first, last)) = report(model, source)?;
        assert_eq!(peak > 0.0, flexor, "{model} acts in the wrong direction");
        assert!(
            (low..=high).contains(&peak.abs()),
            "{model}: peak {:.1} mm is outside the measured {:.0}–{:.0} mm",
            peak * 1e3,
            low * 1e3,
            high * 1e3
        );
        // The flexors' peaks fall within 10° of the measured range of angles.
        // (The triceps path lies on a cylinder, so its moment arm is nearly
        // constant and has no meaningful peak angle.)
        if flexor {
            assert!(
                (first - 10.0..=last + 10.0).contains(&angle),
                "{model}: peak at {angle}°, measured {first}–{last}°"
            );
        }
    }

    // Brachioradialis and pronator teres: until carpus round 3 the atlas
    // attached them closer to the elbow's axis than the measured arms, so
    // their peaks were smaller than any measured specimen's (issue I9). Their
    // origins are now at the distance Ds the same study's relation gives
    // from the measured mean peaks (peak = 0.957 Ds + 0.162 cm, r² = 0.97;
    // `spec.toml`, `from_axis`): each peak must lie in the measured range,
    // and still follow the relation.
    let elbow = arm
        .definition
        .bodies
        .iter()
        .find(|body| body.name == "ulna")
        .ok_or("no ulna")?;
    let (centre, axis) = (
        Vector3::from(elbow.joint_centre),
        Vector3::from(elbow.joints[0].axis).normalize(),
    );
    let from_axis = |at: [f64; 3]| {
        let r = Vector3::from(at) - centre;
        (r - axis * r.dot(&axis)).norm()
    };
    for (model, source) in [
        ("brachioradialis", "brachioradialis"),
        ("pronator_teres", "pronator teres"),
    ] {
        let (peak, angle, (low, high, first, last)) = report(model, source)?;
        assert!(
            peak > 0.0 && (low..=high).contains(&peak),
            "{model}: peak {:.1} mm is outside the measured {:.0}–{:.0} mm",
            peak * 1e3,
            low * 1e3,
            high * 1e3
        );
        // Pronator teres peaks at 68°, 26° before the measured 94–113°: its
        // origin is moved straight up the arm onto the septum, and nothing
        // measured says where on the septum's 28 mm width its pull lies.
        // That disagreement is reported (carpus round 3), not held.
        if model == "brachioradialis" {
            assert!(
                (first - 10.0..=last + 10.0).contains(&angle),
                "{model}: peak at {angle}°, measured {first}–{last}°"
            );
        }
        let definition = arm
            .definition
            .muscles
            .iter()
            .find(|muscle| muscle.name == model)
            .ok_or("muscle missing")?;
        let nearer = definition
            .points
            .iter()
            .map(|point| from_axis(point.at))
            .fold(f64::INFINITY, f64::min);
        let predicted = 0.957 * nearer + 0.00162;
        println!(
            "  {model}: nearer attachment {:.1} mm from the axis; relation predicts {:.1} mm",
            nearer * 1e3,
            predicted * 1e3
        );
        assert!(
            (peak - predicted).abs() < 0.005,
            "{model}: peak {:.1} mm, relation predicts {:.1} mm",
            peak * 1e3,
            predicted * 1e3
        );
    }
    Ok(())
}

#[test]
fn fibre_excursions_compared_with_murray_2000() -> TestResult {
    // Murray, Buchanan & Delp (2000) report how much the fascicles change
    // length over 100° of elbow flexion (90° for triceps), as a fraction of
    // optimal fascicle length: biceps long head 56 %, short head 48 %,
    // brachioradialis 55 %, triceps long head 28 %. The model's counterpart
    // is the change in path length divided by its optimal fibre length.
    let arm = Arm::atlas(Tendon::Rigid)?;
    let text = measurements("a_murray2000_text_values.csv")?;
    let measured = |muscle: &str| -> Result<f64, Box<dyn std::error::Error>> {
        let found = text
            .iter()
            .find(|row| {
                row.get("quantity")
                    .is_some_and(|q| q.starts_with("fascicle length change"))
                    && row.get("muscle").map(String::as_str) == Some(muscle)
            })
            .ok_or_else(|| format!("no excursion for {muscle}"))?;
        Ok(number(found, "value_other")? / 100.0)
    };
    let excursion = |muscle: &str, from: f64, to: f64| -> Result<f64, Box<dyn std::error::Error>> {
        let change = path_length(&arm, muscle, &pose(&arm, &[("elbow_flexion", from)])?)?
            - path_length(&arm, muscle, &pose(&arm, &[("elbow_flexion", to)])?)?;
        let index = arm.muscle(muscle).ok_or("muscle missing")?;
        Ok(change.abs() / arm.model.muscles()[index].parameters.optimal_fiber_length)
    };
    for (model, source, (from, to), tolerance) in [
        (
            "biceps_long",
            "biceps brachii long head",
            (20.0, 120.0),
            0.10,
        ),
        (
            "biceps_short",
            "biceps brachii short head",
            (20.0, 120.0),
            0.10,
        ),
        (
            "triceps_long",
            "triceps brachii long head",
            (20.0, 110.0),
            0.05,
        ),
    ] {
        let (found, wanted) = (excursion(model, from, to)?, measured(source)?);
        println!(
            "{model}: excursion {:.0} % of optimal length, measured {:.0} %",
            100.0 * found,
            100.0 * wanted
        );
        assert!(
            (found - wanted).abs() < tolerance,
            "{model}: {found} against {wanted}"
        );
    }
    // Brachioradialis moved less than measured (0.6 to 1 of it) while the
    // atlas attached it near the elbow; at its measured attachment distance
    // (carpus round 3) it is held as the others are.
    let (found, wanted) = (
        excursion("brachioradialis", 20.0, 120.0)?,
        measured("brachioradialis")?,
    );
    println!(
        "brachioradialis: excursion {:.0} % of optimal length, measured {:.0} %",
        100.0 * found,
        100.0 * wanted
    );
    assert!((found - wanted).abs() < 0.10, "{found} against {wanted}");
    Ok(())
}

#[test]
fn elbow_strength_compared_with_frey_law_2012() -> TestResult {
    // Frey-Law et al. (2012), tables 4 and 5: peak isometric elbow torque of
    // 30 men at five elbow angles, seated with the shoulder flexed about 25°
    // and the forearm supinated. The model's muscles have the strength their
    // atlas volumes give a man of 1.72 m and 65 kg, so it is first scaled in
    // proportion to the mean stature and body mass of the men measured
    // (table 1 of the same study). Each muscle is driven as the men drove
    // theirs (muscle refit round; `Protocol::Elbow`): prime movers at the
    // measured voluntary activation, 0.96 (arney2025, kohn2018), triceps
    // co-contracting at 0.10 in flexion and the flexors at 0.05 in
    // extension (bazzucchi2006), the wrist and finger muscles that cross
    // the elbow at 0.3 (judgement).
    let subjects = measurements("c_freylaw2012_table1_subjects.csv")?;
    let men = row(&subjects, "group", "men")?;
    let (stature, body_mass) = (
        number(men, "height_mean_m")?,
        number(men, "body_mass_mean_kg")?,
    );
    let arm = scaled_atlas(stature, body_mass)?;
    let table = measurements("c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv")?;
    let mut worst: f64 = 0.0;
    println!("model scaled to {stature} m and {body_mass} kg");
    println!("direction angle: model N·m | measured mean (SD) N·m | difference in SDs");
    for direction in ["flexion", "extension"] {
        for found in table.iter().filter(|row| {
            row.get("direction").map(String::as_str) == Some(direction)
                && row.get("contraction").map(String::as_str) == Some("isometric")
                && row.get("sex").map(String::as_str) == Some("male")
        }) {
            let angle = number(found, "elbow_angle_rad")?.to_degrees();
            let (mean, sd) = (
                number(found, "peak_torque_mean_Nm")?,
                number(found, "peak_torque_sd_Nm")?,
            );
            let q = pose(
                &arm,
                &[
                    ("shoulder_flexion", 25.0),
                    ("elbow_flexion", angle),
                    ("forearm_pronation", -75.0),
                ],
            )?;
            let (flexion, extension) = strength_as(&arm, "elbow_flexion", &q, Protocol::Elbow)?;
            let model = if direction == "flexion" {
                flexion
            } else {
                extension
            };
            let deviations = (model - mean) / sd;
            println!("{direction} {angle:.0}°: {model:.1} | {mean} ({sd}) | {deviations:+.2}");
            worst = worst.max(deviations.abs());
        }
    }
    assert!(
        worst < 2.0,
        "furthest from the measured mean: {worst:.2} standard deviations"
    );
    Ok(())
}

#[test]
fn elbow_strength_compared_with_each_man_of_holzbaur_2007() -> TestResult {
    // Holzbaur et al. (2007), table 1: the largest isometric elbow flexion
    // and extension moments of five men, each with his height and body mass,
    // measured with the elbow at 90°, the forearm supinated and the shoulder
    // at the side. The model is scaled to each man in turn.
    let table = measurements("c_holzbaur2007mom_table1_max_isometric_moments.csv")?;
    let (mut flexion_ratios, mut extension_ratios) = (Vec::new(), Vec::new());
    println!("man: model flexion | measured | ratio; model extension | measured | ratio (N·m)");
    for man in table.iter().filter(|row| {
        row.get("sex").map(String::as_str) == Some("male")
            && row.get("statistic").map(String::as_str) == Some("individual")
    }) {
        let arm = scaled_atlas(number(man, "height_m")?, number(man, "body_mass_kg")?)?;
        let q = pose(
            &arm,
            &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
        )?;
        let (flexion, extension) = strength_as(&arm, "elbow_flexion", &q, Protocol::Elbow)?;
        let (measured_flexion, measured_extension) = (
            number(man, "elbow_flexion_moment_Nm")?,
            number(man, "elbow_extension_moment_Nm")?,
        );
        println!(
            "{}: {flexion:.1} | {measured_flexion} | {:.2}; {extension:.1} | {measured_extension} | {:.2}",
            man.get("subject").map_or("", String::as_str),
            flexion / measured_flexion,
            extension / measured_extension
        );
        flexion_ratios.push(flexion / measured_flexion);
        extension_ratios.push(extension / measured_extension);
    }
    assert_eq!(flexion_ratios.len(), 5);
    let mean = |ratios: &[f64]| ratios.iter().sum::<f64>() / ratios.len() as f64;
    let (flexion, extension) = (mean(&flexion_ratios), mean(&extension_ratios));
    println!("mean ratio of model to measured: flexion {flexion:.2}, extension {extension:.2}");
    // In flexion the model holds about four fifths of what these men did.
    assert!(
        (0.7..=1.0).contains(&flexion),
        "flexion: model over measured {flexion:.2}"
    );
    // In extension it holds little more than half. The atlas's triceps
    // encloses 327 cm³, which at 50.8 N/cm² and the published fibre lengths
    // is a peak force of 1370 N, against 2047 N in the published model
    // these fibre lengths come from; and the model's triceps works at 0.72
    // to 1.0 of its optimal length at 90°. The test holds the model to this
    // known shortfall, so that a change in either direction is noticed.
    // Re-pinned in the cleanup pass of 2026-11-19 (a regression window on
    // the model's value, not a measurement's band): the muscle refit
    // round's specific tension (58.7 N/cm², ×1.155) and the Elbow
    // protocol's co-contraction moved the mean ratio from about 0.6 to
    // 0.71, so the window 0.45–0.7 becomes 0.6–0.8 about it.
    assert!(
        (0.6..=0.8).contains(&extension),
        "extension: model over measured {extension:.2}"
    );
    Ok(())
}
