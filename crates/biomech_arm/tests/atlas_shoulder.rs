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

use biomech::integrate::{tr_bdf2, ImplicitError, Tolerance};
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
///
/// Every joint is held to it. When the controller asked for the activations
/// wanted at the present instant, forearm rotation strayed 5.8° and wrist
/// deviation 4.3°: each activation followed its wanted value a horizon
/// (20 ms) late, every joint strayed in proportion to the horizon, and the
/// two joints that turn least mass (0.0015 and 0.0040 kg·m² with the
/// kilogram in the hand, against 0.14 at the elbow) strayed most, because
/// the joint forces the shoulder and elbow fell behind by accelerate them
/// most. Planned for the end of the horizon (`track_ahead`), no joint
/// strays more than 0.33°.
const NEAR: f64 = 3.0;

/// What one run of the whole-arm task did.
struct WholeArmRun {
    names: Vec<String>,
    /// Each joint's largest departure from the target motion, its distance
    /// from the target pose at the end and its speed then (radians, rad/s).
    strayed: Vec<f64>,
    ended: Vec<f64>,
    end_speed: Vec<f64>,
    /// Each joint's largest shortfall of the muscles, in N·m.
    shortfall: Vec<f64>,
    /// Work of the active fibres, energy taken by joint damping, energy
    /// gained by the arm, of it the height gained and the energy gained by
    /// the tendons, in joules.
    work: f64,
    lost: f64,
    gained: f64,
    raised: f64,
    tendon_gained: f64,
    /// Each muscle's largest activation, its tendon's least and greatest
    /// strain and its fibres' shortest and longest length over optimal.
    activation: Vec<f64>,
    strain: Vec<(f64, f64)>,
    fibre: Vec<(f64, f64)>,
    muscles: Vec<String>,
}

/// A whole-arm run that stopped before its end because its time step fell
/// below the integrator's minimum: when, and each joint's largest departure
/// from the target motion until then (radians).
#[derive(Debug)]
struct Stopped {
    time: f64,
    strayed: Vec<f64>,
}

impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the run stopped at {:.3} s, its step too small",
            self.time
        )
    }
}

impl Error for Stopped {}

/// From the arm hanging at the side with a kilogram in the hand, every one
/// of the seven joints free, to the hand in front of the chest: shoulder
/// raised forward and a little sideways and turned inward, elbow bent,
/// forearm half pronated, wrist a little extended; in 1.5 s along a
/// minimum-jerk motion, then held for 0.5 s.
///
/// `tendons_as_stretched` chooses how the controller reckons each muscle's
/// force when the tendons stretch: with its tendon as stretched as it is,
/// or at slack length.
fn whole_arm(tendon: Tendon, tendons_as_stretched: bool) -> Result<WholeArmRun, Box<dyn Error>> {
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let definition = definition.carrying("grip", 1.0)?;
    let arm = Arm::assemble(definition, tendon)?;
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
    // With rigid tendons the choice changes nothing.
    let tracking = Tracking::critically_damped(20.0, 0.02);
    let tracking = if tendons_as_stretched {
        tracking.with_tendons_as_stretched()
    } else {
        tracking
    };
    let model = arm
        .model
        .clone()
        .with_damping(DVector::from_column_slice(&DAMPING))?;
    let count = model.muscles().len();

    // Start at rest holding the weight: the activations the controller
    // asks for there, with the tendons, when they stretch, in balance.
    let balanced = |activations: &[f64]| -> Result<Vec<f64>, ModelError> {
        if tendon == Tendon::Stretchy {
            model.tendon_equilibrium(&from, activations)
        } else {
            Ok(Vec::new())
        }
    };
    let mut holding = vec![0.02; count];
    for _ in 0..3 {
        let guess = model.pack(&from, &DVector::zeros(7), &holding, &balanced(&holding)?)?;
        let still = Target::hold(from.clone());
        let first = model.track_ahead(&guess, &still, &still, tracking)?;
        println!(
            "holding the weight at the side: shortfall {:?} N·m",
            first.shortfall.as_slice()
        );
        holding = first.wanted_activations;
    }
    let start = model.pack(&from, &DVector::zeros(7), &holding, &balanced(&holding)?)?;

    let n = start.len();
    let mut augmented = DVector::zeros(n + 2);
    augmented.rows_mut(0, n).copy_from(&start);
    let mut shortfall = vec![0.0_f64; 7];
    // Each pose's muscle paths are found once, for both calls and for the
    // Jacobian's columns that leave the pose unchanged.
    let mut paths = PathMemo::new(&model);
    let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let state = y.rows(0, n).into_owned();
        let target = Target::minimum_jerk(&from, &to, duration, t);
        let ahead = Target::minimum_jerk(&from, &to, duration, t + tracking.activation_horizon);
        let command = paths.track_ahead(&state, &target, &ahead, tracking)?;
        for (joint, largest) in shortfall.iter_mut().enumerate() {
            *largest = largest.max(command.shortfall[joint].abs());
        }
        let evaluation = paths.evaluate(&state, &command.excitations)?;
        let mut dy = DVector::zeros(n + 2);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.active_power;
        dy[n + 1] = evaluation.damping_power;
        Ok(dy)
    };
    let mut strayed = vec![0.0_f64; 7];
    let mut activation = vec![0.0_f64; count];
    let mut strain = vec![(f64::INFINITY, f64::NEG_INFINITY); count];
    let mut fibre = vec![(f64::INFINITY, f64::NEG_INFINITY); count];
    let started = std::time::Instant::now();
    let mut reported = 0.0;
    println!("{tendon:?} tendons. time, s: each joint's angle minus its target, degrees");
    let mut observe = |t: f64, y: &DVector<f64>| {
        let target = Target::minimum_jerk(&from, &to, duration, t);
        if t >= reported {
            let errors: Vec<String> = (0..7)
                .map(|joint| format!("{:+.2}", (y[joint] - target.q[joint]).to_degrees()))
                .collect();
            println!("{t:.3}: {}", errors.join(" "));
            reported += 0.05;
        }
        for (joint, largest) in strayed.iter_mut().enumerate() {
            *largest = largest.max((y[joint] - target.q[joint]).abs());
        }
        let state = y.rows(0, n).into_owned();
        let activations = &state.as_slice()[14..14 + count];
        for (largest, now) in activation.iter_mut().zip(activations) {
            *largest = largest.max(*now);
        }
        // What the muscles are doing does not depend on the excitations.
        if let Ok(evaluation) = model.evaluate(&state, activations) {
            for (index, muscle) in evaluation.muscles.iter().enumerate() {
                let (s, l) = (muscle.state.tendon_strain, muscle.state.norm_fiber_length);
                strain[index] = (strain[index].0.min(s), strain[index].1.max(s));
                fibre[index] = (fibre[index].0.min(l), fibre[index].1.max(l));
            }
        }
    };
    // The energy account is integrated with the motion, so what it leaves
    // unaccounted is the integrator's error: 1.5e-5 J of the rigid run's
    // 9.85 J at a tolerance of 1e-7 (fifteen parts in ten million), 3e-6 J
    // at 1e-8, with every number quoted below unchanged to its last digit.
    let tolerance = Tolerance {
        absolute: 1e-8,
        relative: 1e-8,
    };
    let integrated = tr_bdf2(
        &mut derivative,
        0.0,
        duration + hold,
        &augmented,
        tolerance,
        &mut observe,
    );
    let (end, work_done) = match integrated {
        Ok(found) => found,
        Err(ImplicitError::StepTooSmall { time, .. }) => {
            return Err(Box::new(Stopped {
                time,
                strayed: strayed.clone(),
            }))
        }
        Err(error) => return Err(error.into()),
    };
    let names: Vec<String> = arm.coordinates.iter().map(|c| c.name.clone()).collect();
    let before = model.energy(&start)?;
    let after = model.energy(&end.rows(0, n).into_owned())?;
    let run = WholeArmRun {
        strayed,
        ended: (0..7).map(|joint| end[joint] - to[joint]).collect(),
        end_speed: (0..7).map(|joint| end[7 + joint]).collect(),
        shortfall,
        work: end[n],
        lost: end[n + 1],
        gained: after.total() - before.total(),
        raised: after.gravitational - before.gravitational,
        tendon_gained: after.tendon - before.tendon,
        activation,
        strain,
        fibre,
        muscles: model.muscles().iter().map(|m| m.name.clone()).collect(),
        names,
    };
    for joint in 0..7 {
        println!(
            "{}: strayed {:.2}° at most, ended {:.2}° from the target, largest shortfall {:.2e} N·m",
            run.names[joint],
            run.strayed[joint].to_degrees(),
            run.ended[joint].to_degrees(),
            run.shortfall[joint]
        );
    }
    println!(
        "fibre work {:.3} J, damping loss {:.4} J, energy gained {:.3} J (of which raising the \
         arm and the weight {:.3} J, passively stretched fibres {:.3} J, tendons {:.3} J), \
         unaccounted {:.2e} J; {} steps in {:.1} s",
        run.work,
        run.lost,
        run.gained,
        run.raised,
        after.passive_fibre - before.passive_fibre,
        run.tendon_gained,
        run.gained - (run.work - run.lost),
        work_done.accepted_steps,
        started.elapsed().as_secs_f64()
    );
    let mut hardest: Vec<usize> = (0..count).collect();
    hardest.sort_by(|a, b| run.activation[*b].total_cmp(&run.activation[*a]));
    println!("largest activation reached:");
    for &muscle in hardest.iter().take(8) {
        println!("    {} {:.2}", run.muscles[muscle], run.activation[muscle]);
    }
    Ok(run)
}

/// The checks both runs pass.
fn check_whole_arm(run: &WholeArmRun, ended: f64) {
    for joint in 0..7 {
        let name = &run.names[joint];
        let strayed = run.strayed[joint].to_degrees();
        assert!(
            strayed < NEAR,
            "{name} strayed {strayed:.2}° from the target motion"
        );
        assert!(
            run.ended[joint].abs().to_degrees() < ended,
            "{name} ended {:.2}° from the target",
            run.ended[joint].to_degrees()
        );
        assert!(run.end_speed[joint].abs() < 0.05, "{name} is still moving");
        assert!(
            run.shortfall[joint] < 1e-6,
            "the muscles fell {} N·m short at {name}",
            run.shortfall[joint]
        );
    }
    assert!(run.raised > 2.0);
    assert!(
        (run.gained - (run.work - run.lost)).abs() < 1e-5 * run.work,
        "gained {} J, fibre work {} J, damping loss {} J",
        run.gained,
        run.work,
        run.lost
    );
}

#[test]
fn the_whole_arm_moves_a_held_kilogram_to_a_target_pose() -> TestResult {
    let run = whole_arm(Tendon::Rigid, true)?;
    // Measured: every joint ends within 0.01° of the target.
    check_whole_arm(&run, 0.1);
    // The numbers the chapter "The whole arm in one dimension" quotes for
    // this run: the largest stray, the largest error at the end, the energy
    // account and the three hardest-working muscles.
    // Since modelling round M-A (before: 0.33°, 0.01°, 11.01, 0.87 and
    // 10.14 J, 0.82, 0.70 and 0.60); the chapter is to follow.
    let quoted = Quoted {
        strayed: 0.30,
        ended: 0.01,
        // 9.90 J with the ulna and radius sharing one centre of mass (until
        // the line-model round wrist-hand gave each its own bone); 9.88 and
        // 9.01 J before that round held the wrist tendons under their
        // retinacula; 9.85 and 8.98 before round P17's 85 mm medial head of
        // triceps.
        work: 9.89,
        lost: 0.87,
        gained: 9.03,
        tendons: 0.0,
        activations: [
            ("infraspinatus", 0.80),
            ("deltoid_acromial", 0.68),
            ("deltoid_clavicular", 0.56),
        ],
    };
    check_quoted(&run, &quoted)
}

#[test]
fn the_whole_arm_moves_a_held_kilogram_with_stretching_tendons() -> TestResult {
    let run = whole_arm(Tendon::Stretchy, true)?;
    // Measured: wrist flexion ends 0.11° from the target, the others within
    // 0.05°, every joint at rest (0.015 rad/s at most). Before the fix
    // round the controller reckoned each tendon as held still, so it
    // counted on the force-velocity loss of fibres moving with the whole
    // path when the stretching tendon took some of that motion: it
    // undid more of the fibres' damping than they have, and with the
    // measured force-velocity curve (twice as steep at rest as the
    // published one) the wrist swung about a degree either way to the end
    // of the hold, and on through a 2 s hold.
    check_whole_arm(&run, 0.5);
    // The tendons store energy: 0.46 J more at the end than at the start.
    assert!(run.tendon_gained > 0.3, "{}", run.tendon_gained);
    println!("tendon strain and fibre length over optimal, least to greatest:");
    for (index, name) in run.muscles.iter().enumerate() {
        println!(
            "    {name}: strain {:.4} to {:.4}, fibre {:.3} to {:.3}",
            run.strain[index].0, run.strain[index].1, run.fibre[index].0, run.fibre[index].1
        );
    }
    // The medial head of triceps has a tendon 3.8 mm long (issue I10). It is
    // stretched by 0.14 to 0.45 per cent. Since P17 set its optimal fibre
    // length to 85 mm (reports r14a2 and p17; it was 114 mm), its fibres run from 0.711
    // to 1.004 of optimal, so the upper limit is 1.01, not 1.0 (owner's
    // decision, 2026-11-18).
    let medial = run
        .muscles
        .iter()
        .position(|name| name == "triceps_medial")
        .ok_or("no medial head of triceps")?;
    let (strain, fibre) = (run.strain[medial], run.fibre[medial]);
    assert!(strain.0 > 0.0 && strain.1 < 0.01, "{strain:?}");
    assert!(fibre.0 > 0.7 && fibre.1 < 1.01, "{fibre:?}");
    // The numbers the chapter quotes for this run.
    // Since modelling round M-A and the I47 fix round's reckoning of each
    // tendon as stretching at its present rate (before M-A: 1.06°, 0.16°,
    // 11.70, 0.87, 10.83 and 0.68 J, 0.82, 0.71 and 0.60; after M-A with
    // the tendons reckoned as held still, the wrist still swinging: 2.18°,
    // 0.28°, 10.52, 0.87, 9.65 and 0.47 J, 0.79, 0.68, 0.56); the chapter
    // is to follow.
    let quoted = Quoted {
        // 1.67°, 0.11°, 10.55, 9.68 and 0.47 J before the line-model round
        // wrist-hand held the wrist tendons under their retinacula; 10.51,
        // 9.65 and 0.46 J before round P17's 85 mm medial head of triceps.
        // 10.64 and 9.77 J with the ulna and radius sharing one centre of
        // mass, before the same round gave each its own bone.
        strayed: 1.57,
        ended: 0.08,
        work: 10.63,
        lost: 0.87,
        gained: 9.76,
        tendons: 0.54,
        activations: [
            ("infraspinatus", 0.78),
            ("deltoid_acromial", 0.68),
            ("deltoid_clavicular", 0.56),
        ],
    };
    check_quoted(&run, &quoted)
}

#[test]
fn tendons_reckoned_at_slack_length_leave_the_held_arm_off_its_target() -> TestResult {
    // The controller's reckoning before it could take the tendons as
    // stretched. Before modelling round M-A the run reached its end and the
    // held pose settled where the controller's correction balanced the
    // error of its reckoning, wrist flexion 8.2° from the target (the
    // chapter quotes it). Since extensor carpi ulnaris has the 4.1 cm fibres
    // measured in living adults (6.2 cm before) on its 24 cm tendon, the
    // reckoning sends the wrist off its range instead. Reckoned at slack
    // length, a stretched tendon's stretch is counted as fibre length: at
    // 40 N, two per cent of 24 cm, 5 mm, which is 0.12 of the shorter
    // fibres' optimal length (0.08 of the longer). As the wrist turns
    // towards the thumb, the controller counts the relaxed ulnar extensor,
    // at 1.4 of optimal length, as 1.5 and so on the steep part of the
    // passive curve, about twice the passive pull its tendon carries; it
    // leaves the ulnar deviators off (the extensor at the floor of
    // activation), the wrist turns further, the extensor is stretched more
    // and the over-reckoning grows. Wrist deviation runs 34° from its target
    // by 1.3 s, past the end of the wrist's range towards the thumb (24°),
    // where the thumb's muscles shorten fast and the time step falls below
    // the integrator's minimum. With the tendons reckoned as stretched the
    // same run settles within 0.11° (see the test above). The joints have no
    // stops at the ends of their ranges in this model.
    let stopped = match whole_arm(Tendon::Stretchy, false) {
        Ok(run) => {
            return Err(format!(
                "the run reached its end, wrist deviation {:.2}° from the target",
                run.ended[6].to_degrees()
            )
            .into())
        }
        Err(error) => error.downcast::<Stopped>()?,
    };
    println!("{stopped}");
    // Before the end of the 1.5 s move.
    assert!(stopped.time > 1.0 && stopped.time < 1.5, "{stopped}");
    // Target 5° towards the little finger; the range towards the thumb ends
    // at 24°.
    let deviation = stopped.strayed[6].to_degrees();
    assert!(deviation > 29.0, "wrist deviation strayed {deviation:.1}°");
    Ok(())
}

/// What the chapter "The whole arm in one dimension" quotes of a whole-arm
/// run: the largest stray of any joint from the target motion and the
/// largest error of any joint at the end (degrees), the fibres' work, the
/// damping's loss, the arm's gain and the tendons' share of it (joules),
/// and the largest activation of three muscles.
struct Quoted {
    strayed: f64,
    ended: f64,
    work: f64,
    lost: f64,
    gained: f64,
    tendons: f64,
    activations: [(&'static str, f64); 3],
}

/// Holds a run to the numbers quoted of it, each to the last digit quoted.
fn check_quoted(run: &WholeArmRun, quoted: &Quoted) -> TestResult {
    let largest = |values: &[f64]| values.iter().fold(0.0_f64, |most, v| most.max(v.abs()));
    let round = 0.006;
    let found = [
        (
            "largest stray",
            largest(&run.strayed).to_degrees(),
            quoted.strayed,
        ),
        (
            "largest error at the end",
            largest(&run.ended).to_degrees(),
            quoted.ended,
        ),
        ("fibre work", run.work, quoted.work),
        ("damping loss", run.lost, quoted.lost),
        ("energy gained", run.gained, quoted.gained),
        ("tendon energy gained", run.tendon_gained, quoted.tendons),
    ];
    for (what, found, said) in &found {
        println!("{what}: {found:.4} (quoted {said})");
    }
    for (what, found, said) in found {
        assert!(
            (found - said).abs() < round,
            "{what}: {found} against {said}"
        );
    }
    // The chapter gives the account as closing to within 0.00001 J.
    let unaccounted = run.gained - (run.work - run.lost);
    assert!(unaccounted.abs() < 1e-5, "unaccounted {unaccounted} J");
    for (name, said) in quoted.activations {
        let muscle = run
            .muscles
            .iter()
            .position(|muscle| muscle == name)
            .ok_or_else(|| format!("no muscle {name}"))?;
        let found = run.activation[muscle];
        println!("{name}: largest activation {found:.4} (quoted {said})");
        assert!(
            (found - said).abs() < round,
            "{name}: {found} against {said}"
        );
    }
    Ok(())
}
