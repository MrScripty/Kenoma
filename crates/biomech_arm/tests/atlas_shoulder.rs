//! The shoulder muscles of the arm built from the anatomy atlas, compared
//! with anatomy and with published measurements, and the whole arm moving a
//! held weight.
//!
//! The model's shoulder is a ball joint at the centre of the head of the
//! humerus. The shoulder blade and collar bone do not move. In a living
//! shoulder they supply about a third of the arm's elevation, so a given
//! angle of the model's humerus against the trunk stands for a smaller
//! angle of a real humerus against its shoulder blade, and the comparisons
//! below with measurements made on moving shoulder blades are loose for
//! that reason.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::integrate::{tr_bdf2, Tolerance};
use biomech::model::{ModelError, PathMemo, Tendon};
use biomech::task::{Target, Tracking};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::{
    measurements, moment_arm, norm_fibre_length, number, pose, scaled_atlas, strength, TestResult,
};
use nalgebra::DVector;

const SHOULDER: [&str; 15] = [
    "deltoid_clavicular",
    "deltoid_acromial",
    "deltoid_spinal",
    "supraspinatus",
    "infraspinatus",
    "teres_minor",
    "subscapularis",
    "teres_major",
    "pectoralis_major_clavicular",
    "pectoralis_major_sternocostal",
    "pectoralis_major_abdominal",
    "coracobrachialis",
    "latissimus_dorsi_superior",
    "latissimus_dorsi_middle",
    "latissimus_dorsi_inferior",
];

#[test]
fn shoulder_muscles_act_as_anatomy_says() -> TestResult {
    let arm = Arm::atlas(Tendon::Rigid)?;
    let check = |muscle: &str,
                 coordinate: &str,
                 sign: f64,
                 angles: &[f64],
                 held: &[(&str, f64)]|
     -> TestResult {
        for angle in angles {
            let mut pairs = held.to_vec();
            pairs.push((coordinate, *angle));
            let found = moment_arm(&arm, muscle, coordinate, &pose(&arm, &pairs)?)?;
            assert!(
                found * sign > 0.002,
                "{muscle} about {coordinate} at {angle}°: {:.1} mm",
                found * 1e3
            );
        }
        Ok(())
    };
    // Raising the arm sideways: the middle of the deltoid and supraspinatus
    // from the start; the front of the deltoid once the arm is up.
    for muscle in ["deltoid_acromial", "supraspinatus"] {
        check(
            muscle,
            "shoulder_abduction",
            1.0,
            &[0.0, 30.0, 60.0, 90.0],
            &[],
        )?;
    }
    check(
        "deltoid_clavicular",
        "shoulder_abduction",
        1.0,
        &[60.0, 90.0, 120.0],
        &[],
    )?;
    // Pulling it down to the side.
    for muscle in [
        "teres_major",
        "pectoralis_major_sternocostal",
        "pectoralis_major_abdominal",
        "latissimus_dorsi_middle",
        "latissimus_dorsi_inferior",
        "triceps_long",
    ] {
        check(muscle, "shoulder_abduction", -1.0, &[30.0, 60.0, 90.0], &[])?;
    }
    // Raising the arm forward.
    for muscle in [
        "deltoid_clavicular",
        "pectoralis_major_clavicular",
        "coracobrachialis",
        "biceps_short",
    ] {
        check(muscle, "shoulder_flexion", 1.0, &[0.0, 30.0, 60.0], &[])?;
    }
    // Pulling it back.
    for muscle in [
        "deltoid_spinal",
        "teres_major",
        "latissimus_dorsi_superior",
        "latissimus_dorsi_middle",
        "triceps_long",
    ] {
        check(
            muscle,
            "shoulder_flexion",
            -1.0,
            &[20.0, 50.0, 80.0, 110.0],
            &[],
        )?;
    }
    // Turning the arm inward, with the arm at the side.
    let side: &[(&str, f64)] = &[("elbow_flexion", 90.0)];
    for muscle in [
        "subscapularis",
        "deltoid_clavicular",
        "pectoralis_major_clavicular",
        "pectoralis_major_sternocostal",
        "latissimus_dorsi_superior",
        "latissimus_dorsi_middle",
    ] {
        check(muscle, "shoulder_rotation", 1.0, &[-40.0, 0.0, 30.0], side)?;
    }
    // Teres major turns it inward too, weakly, until it is turned well in.
    check("teres_major", "shoulder_rotation", 1.0, &[-40.0, 0.0], side)?;
    // Turning it outward.
    for muscle in ["infraspinatus", "teres_minor", "deltoid_spinal"] {
        check(muscle, "shoulder_rotation", -1.0, &[-20.0, 0.0, 30.0], side)?;
    }
    // The long head of biceps runs over the head of the humerus and down
    // its groove: three or more points, and in front of the shoulder.
    let biceps = arm.muscle("biceps_long").ok_or("no biceps")?;
    assert_eq!(arm.definition.muscles[biceps].points.len(), 3);
    assert_eq!(arm.definition.muscles[biceps].points[1].body, "humerus");
    Ok(())
}

/// The model's moment arm about `coordinate`, the weighted mean of
/// `muscles` by peak force, at `angle`.
fn mean_arm(
    arm: &Arm,
    muscles: &[&str],
    coordinate: &str,
    angle: f64,
) -> Result<f64, Box<dyn Error>> {
    let q = pose(arm, &[(coordinate, angle)])?;
    let (mut sum, mut total) = (0.0, 0.0);
    for name in muscles {
        let index = arm
            .muscle(name)
            .ok_or_else(|| format!("no muscle {name}"))?;
        let force = arm.model.muscles()[index].parameters.max_isometric_force;
        sum += force * moment_arm(arm, name, coordinate, &q)?;
        total += force;
    }
    Ok(sum / total)
}

#[test]
fn shoulder_moment_arms_compared_with_ackland_2008() -> TestResult {
    // Ackland et al. (2008), table 1: for each muscle part, the largest and
    // the smallest moment arm met between 2.5° and 120° of abduction in the
    // plane of the body and of flexion, in eight cadaver shoulders, with
    // the angles at which they occurred. The shoulder blades of those
    // specimens moved; the model's does not (see the top of this file).
    // The model is compared at the same two angles of its humerus against
    // the trunk.
    let arm = Arm::atlas(Tendon::Rigid)?;
    let table = measurements("a_ackland2008_table1_shoulder_moment_arm_extrema.csv")?;
    let parts: [(&str, &str, &[&str]); 15] = [
        ("deltoid", "anterior", &["deltoid_clavicular"]),
        ("deltoid", "middle", &["deltoid_acromial"]),
        ("deltoid", "posterior", &["deltoid_spinal"]),
        ("supraspinatus", "anterior", &["supraspinatus"]),
        ("supraspinatus", "posterior", &["supraspinatus"]),
        ("infraspinatus", "superior", &["infraspinatus"]),
        ("infraspinatus", "inferior", &["infraspinatus"]),
        ("subscapularis", "middle", &["subscapularis"]),
        ("teres minor", "", &["teres_minor"]),
        ("teres major", "", &["teres_major"]),
        (
            "pectoralis major",
            "superior",
            &["pectoralis_major_clavicular"],
        ),
        (
            "pectoralis major",
            "middle",
            &["pectoralis_major_sternocostal"],
        ),
        (
            "pectoralis major",
            "inferior",
            &["pectoralis_major_abdominal"],
        ),
        ("latissimus dorsi", "middle", &["latissimus_dorsi_middle"]),
        (
            "latissimus dorsi",
            "inferior",
            &["latissimus_dorsi_inferior"],
        ),
    ];
    println!("muscle part, motion: model at the angle of the measured largest (mm) | measured largest; model at the angle of the measured smallest | measured smallest");
    let mut wrong_way = Vec::new();
    let mut far = Vec::new();
    for (muscle, part, model) in parts {
        for (motion, coordinate) in [
            ("coronal-plane abduction", "shoulder_abduction"),
            ("flexion", "shoulder_flexion"),
        ] {
            let found = table
                .iter()
                .find(|row| {
                    row.get("muscle").map(String::as_str) == Some(muscle)
                        && row.get("sub_region").map(String::as_str) == Some(part)
                        && row.get("motion").map(String::as_str) == Some(motion)
                })
                .ok_or_else(|| format!("no row for {muscle} {part} {motion}"))?;
            let (largest, at_largest, smallest, at_smallest) = (
                number(found, "max_moment_arm_m")?,
                number(found, "angle_at_max_orig")?,
                number(found, "min_moment_arm_m")?,
                number(found, "angle_at_min_orig")?,
            );
            let (model_largest, model_smallest) = (
                mean_arm(&arm, model, coordinate, at_largest)?,
                mean_arm(&arm, model, coordinate, at_smallest)?,
            );
            println!(
                "{muscle} {part}, {motion}: {:.1} at {at_largest}° | {:.1}; {:.1} at {at_smallest}° | {:.1}",
                model_largest * 1e3,
                largest * 1e3,
                model_smallest * 1e3,
                smallest * 1e3
            );
            let name = format!("{muscle} {part} {motion}");
            // Where the measured moment arm is 10 mm or more at its
            // largest, the model's must act the same way there.
            if largest.abs() >= 0.010 && model_largest * largest <= 0.0 {
                wrong_way.push(name.clone());
            }
            if (model_largest - largest).abs() > 0.020 {
                far.push(name);
            }
        }
    }
    println!("acting the other way where the measured arm is largest: {wrong_way:?}");
    println!("more than 20 mm from the measured largest: {far:?}");
    assert_eq!(wrong_way, EXPECTED_WRONG_WAY, "{wrong_way:?}");
    assert_eq!(far, EXPECTED_FAR, "{far:?}");
    Ok(())
}

/// Of the thirty comparisons, the three in which the model's moment arm
/// has the opposite sign to the measured one at the angle where the
/// measured one is largest (and 10 mm or more).
///
/// - The front of the deltoid at 120° of flexion: the model's has lost its
///   leverage by then (it flexes with 11 to 18 mm up to 80°), where the
///   measured one was at its greatest. With the shoulder blade fixed, 120°
///   of the model's humerus is far more glenohumeral flexion than a real
///   arm raised to 120° has.
/// - The upper infraspinatus at 28° of abduction and subscapularis at the
///   start of flexion: both measured arms are those of a part of a broad
///   muscle; the model has one line through the centre of the whole
///   muscle, and it passes the other side of the joint centre by 2 mm.
const EXPECTED_WRONG_WAY: [&str; 3] = [
    "deltoid anterior flexion",
    "infraspinatus superior coronal-plane abduction",
    "subscapularis middle flexion",
];
/// The nine in which the model's moment arm is more than 20 mm from the
/// measured one at the angle where the measured one is largest.
///
/// - Supraspinatus and subscapularis in flexion at the start of the
///   movement: the measured arms are 24 to 44 mm, more than the radius of
///   the head of the humerus (22.9 mm on the atlas) that the model's
///   tendons lie on; the model gives 12 mm and −2 mm.
/// - The front of the deltoid in flexion at 120° (above).
/// - The upper pectoralis major: 35 mm of abduction leverage at 120° where
///   11 mm was measured, and 14 mm of flexion leverage at 71° where 54 mm
///   was measured.
/// - The lower pectoralis major and the two lower bundles of latissimus
///   dorsi in flexion: 35 to 44 mm of extension leverage where 8 to 11 mm
///   was measured. These are the muscles from the trunk, whose model paths
///   run from one point on the trunk and stand well off the fixed shoulder
///   blade as the arm rises; in the specimens the shoulder blade turned
///   with the arm.
const EXPECTED_FAR: [&str; 9] = [
    "deltoid anterior flexion",
    "supraspinatus anterior flexion",
    "supraspinatus posterior flexion",
    "subscapularis middle flexion",
    "pectoralis major superior coronal-plane abduction",
    "pectoralis major superior flexion",
    "pectoralis major inferior flexion",
    "latissimus dorsi middle flexion",
    "latissimus dorsi inferior flexion",
];

#[test]
fn rotator_cuff_fibre_lengths_at_the_side_are_those_measured() -> TestResult {
    // Ward et al. (2006), table 1: sarcomere lengths in ten shoulders fixed
    // with the arm at the side, which the model's tendon lengths are set
    // from; and the range of sarcomere lengths the same study modelled over
    // 75° of rotation either way and of abduction.
    let arm = Arm::atlas(Tendon::Rigid)?;
    let lengths = measurements("h_sarcomere_lengths_in_situ.csv")?;
    let at_side = pose(&arm, &[])?;
    let optimal = 2.7;
    println!("muscle: model sarcomere length at the side (µm) | measured; model range over the shoulder's range | the study's modelled range");
    for (muscle, label) in [
        ("supraspinatus", "supraspinatus"),
        ("infraspinatus", "infraspinatus"),
        ("teres_minor", "teres minor"),
        ("subscapularis", "subscapularis"),
    ] {
        let measured = number(
            lengths
                .iter()
                .find(|row| {
                    row.get("quantity").is_some_and(|q| {
                        q.starts_with(&format!("{label} resting sarcomere length"))
                    })
                })
                .ok_or_else(|| format!("no sarcomere length for {label}"))?,
            "value_printed",
        )?;
        let model = optimal * norm_fibre_length(&arm, muscle, &at_side)?;
        let modelled = lengths
            .iter()
            .find(|row| {
                row.get("quantity")
                    .is_some_and(|q| q.starts_with(&format!("{label} MODELLED sarcomere length")))
            })
            .and_then(|row| row.get("value_printed"))
            .cloned()
            .unwrap_or_default();
        // The model's range over 75° of rotation either way (as far as its
        // range allows) and 75° of abduction.
        let (mut shortest, mut longest) = (f64::INFINITY, f64::NEG_INFINITY);
        for abduction in [0.0, 25.0, 50.0, 75.0] {
            for rotation in [-75.0, -50.0, -25.0, 0.0, 25.0, 50.0, 58.0] {
                let q = pose(
                    &arm,
                    &[
                        ("shoulder_abduction", abduction),
                        ("shoulder_rotation", rotation),
                    ],
                )?;
                let length = optimal * norm_fibre_length(&arm, muscle, &q)?;
                shortest = shortest.min(length);
                longest = longest.max(length);
            }
        }
        println!("{muscle}: {model:.2} | {measured}; {shortest:.2} to {longest:.2} | {modelled}");
        assert!((model - measured).abs() < 0.01, "{muscle}: {model} µm");
        assert!(shortest > 1.2 && longest < 4.3, "{muscle}");
    }
    Ok(())
}

#[test]
fn shoulder_strength_compared_with_each_man_of_holzbaur_2007() -> TestResult {
    // Holzbaur et al. (2007), table 1: the largest isometric shoulder
    // abduction and adduction moments of five men, measured with the arm
    // abducted 60°, the elbow straight and the forearm in neutral rotation.
    // The model is scaled to each man in turn. In the men the shoulder
    // blade had turned upward by about a third of the 60°, which shortens
    // the abductors less and lengthens the adductors less than in the
    // model, whose humerus makes the whole 60° against a fixed shoulder
    // blade.
    let table = measurements("c_holzbaur2007mom_table1_max_isometric_moments.csv")?;
    let (mut abduction_ratios, mut adduction_ratios) = (Vec::new(), Vec::new());
    println!("man: model abduction | measured | ratio; model adduction | measured | ratio (N·m)");
    for man in table.iter().filter(|row| {
        row.get("sex").map(String::as_str) == Some("male")
            && row.get("statistic").map(String::as_str) == Some("individual")
    }) {
        let arm = scaled_atlas(number(man, "height_m")?, number(man, "body_mass_kg")?)?;
        let q = pose(&arm, &[("shoulder_abduction", 60.0)])?;
        let (abduction, adduction) = strength(&arm, "shoulder_abduction", &q)?;
        let (measured_abduction, measured_adduction) = (
            number(man, "shoulder_abduction_moment_Nm")?,
            number(man, "shoulder_adduction_moment_Nm")?,
        );
        println!(
            "{}: {abduction:.1} | {measured_abduction} | {:.2}; {adduction:.1} | {measured_adduction} | {:.2}",
            man.get("subject").map_or("", String::as_str),
            abduction / measured_abduction,
            adduction / measured_adduction
        );
        abduction_ratios.push(abduction / measured_abduction);
        adduction_ratios.push(adduction / measured_adduction);
    }
    let mean = |ratios: &[f64]| ratios.iter().sum::<f64>() / ratios.len() as f64;
    let (abduction, adduction) = (mean(&abduction_ratios), mean(&adduction_ratios));
    println!("mean ratio of model to measured: abduction {abduction:.2}, adduction {adduction:.2}");
    assert!(
        (ABDUCTION_BAND.0..=ABDUCTION_BAND.1).contains(&abduction),
        "abduction {abduction:.2}"
    );
    assert!(
        (ADDUCTION_BAND.0..=ADDUCTION_BAND.1).contains(&adduction),
        "adduction {adduction:.2}"
    );
    Ok(())
}

/// The model's shoulder abduction and adduction strength as a fraction of
/// the measured men's, held to what was found so that a change either way
/// is noticed.
///
/// In abduction the model holds two fifths of what the men did. Its
/// abductors at 60° are the middle of the deltoid and supraspinatus; the
/// front of the deltoid, which abducts with 20 to 30 mm in measured
/// shoulders at that height, has 7 mm in the model. The atlas deltoid
/// encloses 318 cm³ (380 cm³, SD 158, in ten living adults), which at 50.8
/// N/cm² is half the peak force of the published model.
const ABDUCTION_BAND: (f64, f64) = (0.3, 0.5);
/// In adduction it holds a third more than they did. The three parts of
/// the atlas pectoralis major enclose 469 cm³ (290 cm³, SD 169, in ten
/// living adults), and with the shoulder blade fixed the adductors from
/// the trunk are longer at 60° than they would be.
const ADDUCTION_BAND: (f64, f64) = (1.2, 1.5);

#[test]
fn shoulder_fibre_lengths_over_the_ranges_of_motion() -> TestResult {
    // The muscles that cross only the shoulder, on a grid of six values of
    // each of its three coordinates over their full ranges.
    let arm = Arm::atlas(Tendon::Rigid)?;
    println!("muscle: shortest to longest fibre length over optimal");
    for muscle in SHOULDER {
        let (mut shortest, mut longest) = (f64::INFINITY, f64::NEG_INFINITY);
        for flexion in 0..6 {
            for abduction in 0..6 {
                for rotation in 0..6 {
                    let mut q = DVector::zeros(arm.coordinates.len());
                    for (name, step) in [
                        ("shoulder_flexion", flexion),
                        ("shoulder_abduction", abduction),
                        ("shoulder_rotation", rotation),
                    ] {
                        let index = arm.coordinate(name).ok_or("no coordinate")?;
                        let [low, high] = arm.coordinates[index].range;
                        q[index] = low + (high - low) * f64::from(step) / 5.0;
                    }
                    let length = norm_fibre_length(&arm, muscle, &q)?;
                    shortest = shortest.min(length);
                    longest = longest.max(length);
                }
            }
        }
        println!("{muscle}: {shortest:.2} to {longest:.2}");
        assert!(
            shortest > 0.4 && longest < 1.7,
            "{muscle}: {shortest:.2} to {longest:.2}"
        );
    }
    Ok(())
}

/// Viscous damping of the seven joints, in N·m·s/rad: chosen, about a
/// tenth of what each joint's muscles can do at one radian per second.
const DAMPING: [f64; 7] = [0.5, 0.5, 0.5, 0.2, 0.05, 0.05, 0.05];

/// How far, in degrees, a joint may stray from the target motion: chosen.
const NEAR: f64 = 3.0;

/// The two joints that stray further, with the limit in degrees each is held
/// to (they stray 5.8° and 4.3°). Their muscles are never short of the
/// torque asked for, and each stray is one smooth lag that peaks in the
/// middle of the motion and is gone at the end. Both joints turn very little
/// mass: 0.0015 and 0.0040 kg·m² with the kilogram in the hand, against 0.14
/// at the elbow. The controller pulls a joint back with its inertia times
/// 400 s⁻², so 5.8° of forearm rotation answers to 0.06 N·m and 4.3° at the
/// wrist to 0.12 N·m; the two heads of biceps alone turn the forearm with up
/// to 6.5 N·m in the target pose. The controller plans as if each muscle's
/// activation followed its wish at once. That this lag is the cause has not
/// been isolated.
const STRAY_FURTHER: [(&str, f64); 2] = [("forearm_pronation", 7.0), ("wrist_deviation", 5.0)];

#[test]
fn the_whole_arm_moves_a_held_kilogram_to_a_target_pose() -> TestResult {
    // From the arm hanging at the side with a kilogram in the hand, every
    // one of the seven joints free, to the hand in front of the chest:
    // shoulder raised forward and a little sideways and turned inward, elbow
    // bent, forearm half pronated, wrist a little extended.
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let definition = definition.carrying("grip", 1.0)?;
    let arm = Arm::assemble(definition, Tendon::Rigid)?;
    assert_eq!(arm.coordinates.len(), 7);
    let from = pose(&arm, &[])?;
    let to = pose(
        &arm,
        &[
            ("shoulder_flexion", 50.0),
            ("shoulder_abduction", 20.0),
            ("shoulder_rotation", 20.0),
            ("elbow_flexion", 80.0),
            ("forearm_pronation", 30.0),
            ("wrist_flexion", -15.0),
            ("wrist_deviation", 5.0),
        ],
    )?;
    let (duration, hold) = (1.5, 0.5);
    let tracking = Tracking::critically_damped(20.0, 0.02);
    let model = arm
        .model
        .clone()
        .with_damping(DVector::from_column_slice(&DAMPING))?;
    let count = model.muscles().len();

    // Start at rest holding the weight: the activations the controller
    // asks for there.
    let resting = vec![0.02; count];
    let guess = model.pack(&from, &DVector::zeros(7), &resting, &[])?;
    let first = model.track(&guess, &Target::hold(from.clone()), tracking)?;
    println!(
        "holding the weight at the side: shortfall {:?} N·m",
        first.shortfall.as_slice()
    );
    let start = model.pack(&from, &DVector::zeros(7), &first.wanted_activations, &[])?;

    let n = start.len();
    let mut augmented = DVector::zeros(n + 2);
    augmented.rows_mut(0, n).copy_from(&start);
    let mut largest_shortfall = DVector::zeros(7);
    // Each pose's muscle paths are found once, for both calls and for the
    // Jacobian's columns that leave the pose unchanged.
    let mut paths = PathMemo::new(&model);
    let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let state = y.rows(0, n).into_owned();
        let target = Target::minimum_jerk(&from, &to, duration, t);
        let command = paths.track(&state, &target, tracking)?;
        for joint in 0..7 {
            if command.shortfall[joint].abs() > largest_shortfall[joint] {
                largest_shortfall[joint] = command.shortfall[joint].abs();
            }
        }
        let evaluation = paths.evaluate(&state, &command.excitations)?;
        let mut dy = DVector::zeros(n + 2);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.active_power;
        dy[n + 1] = evaluation.damping_power;
        Ok(dy)
    };
    let mut largest_error = DVector::zeros(7);
    let mut largest_activation = vec![0.0_f64; count];
    let started = std::time::Instant::now();
    let mut reported = 0.0;
    println!("time, s: each joint's angle minus its target, degrees");
    let mut observe = |t: f64, y: &DVector<f64>| {
        let target = Target::minimum_jerk(&from, &to, duration, t);
        if t >= reported {
            let errors: Vec<String> = (0..7)
                .map(|joint| format!("{:+.2}", (y[joint] - target.q[joint]).to_degrees()))
                .collect();
            println!("{t:.3}: {}", errors.join(" "));
            reported += 0.05;
        }
        for joint in 0..7 {
            let error: f64 = (y[joint] - target.q[joint]).abs();
            if error > largest_error[joint] {
                largest_error[joint] = error;
            }
        }
        for (muscle, largest) in largest_activation.iter_mut().enumerate() {
            *largest = largest.max(y[14 + muscle]);
        }
    };
    let tolerance = Tolerance {
        absolute: 1e-7,
        relative: 1e-7,
    };
    let (end, work_done) = tr_bdf2(
        &mut derivative,
        0.0,
        duration + hold,
        &augmented,
        tolerance,
        &mut observe,
    )?;
    let names: Vec<&str> = arm.coordinates.iter().map(|c| c.name.as_str()).collect();
    for joint in 0..7 {
        println!(
            "{}: strayed {:.2}° at most, ended {:.2}° from the target, largest shortfall {:.2e} N·m",
            names[joint],
            largest_error[joint].to_degrees(),
            (end[joint] - to[joint]).to_degrees(),
            largest_shortfall[joint]
        );
    }
    let before = model.energy(&start)?;
    let after = model.energy(&end.rows(0, n).into_owned())?;
    let (work, lost) = (end[n], end[n + 1]);
    let gained = after.total() - before.total();
    println!(
        "fibre work {work:.3} J, damping loss {lost:.4} J, energy gained {gained:.3} J (of which \
         raising the arm and the weight {:.3} J), unaccounted {:.2e} J; {} steps in {:.1} s",
        after.gravitational - before.gravitational,
        gained - (work - lost),
        work_done.accepted_steps,
        started.elapsed().as_secs_f64()
    );
    let mut hardest: Vec<usize> = (0..count).collect();
    hardest.sort_by(|a, b| largest_activation[*b].total_cmp(&largest_activation[*a]));
    println!("largest activation reached:");
    for &muscle in hardest.iter().take(8) {
        println!(
            "    {} {:.2}",
            model.muscles()[muscle].name,
            largest_activation[muscle]
        );
    }
    for joint in 0..7 {
        let strayed = largest_error[joint].to_degrees();
        match STRAY_FURTHER.iter().find(|(name, _)| *name == names[joint]) {
            None => assert!(
                strayed < NEAR,
                "{} strayed {strayed:.2}° from the target motion",
                names[joint]
            ),
            Some((_, limit)) => assert!(
                strayed >= NEAR && strayed < *limit,
                "{} strayed {strayed:.2}°: expected between {NEAR}° and {limit}° (if it now \
                 stays near, take it off the list)",
                names[joint]
            ),
        }
        assert!(
            (end[joint] - to[joint]).abs().to_degrees() < 1.0,
            "{} ended {:.2}° from the target",
            names[joint],
            (end[joint] - to[joint]).to_degrees()
        );
        assert!(
            end[7 + joint].abs() < 0.05,
            "{} is still moving",
            names[joint]
        );
        assert!(
            largest_shortfall[joint] < 1e-6,
            "the muscles fell {} N·m short at {}",
            largest_shortfall[joint],
            names[joint]
        );
    }
    assert!(after.gravitational - before.gravitational > 2.0);
    assert!(
        (gained - (work - lost)).abs() < 1e-4 * work,
        "gained {gained} J, fibre work {work} J, damping loss {lost} J"
    );
    Ok(())
}
