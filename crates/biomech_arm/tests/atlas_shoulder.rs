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

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::obj::parse_obj;
use biomech::geometry::winding::WindingTree;
use biomech::integrate::{tr_bdf2, ImplicitError, Tolerance};
use biomech::model::{ModelError, PathMemo, Tendon};
use biomech::task::{Target, Tracking};
use biomech_arm::definition::{ArmDefinition, GirdleDefinition};
use biomech_arm::girdle::{capsule_lines, isb_angles, isb_rotation};
use biomech_arm::strength::Protocol;
use biomech_arm::{Arm, Girdle, ATLAS_ARM_JSON};
use common::{measurements, moment_arm, norm_fibre_length, number, pose, strength_as, TestResult};
use nalgebra::{DVector, Matrix3, Vector3};

const SHOULDER: [&str; 18] = [
    "deltoid_clavicular",
    "deltoid_acromial",
    "deltoid_spinal",
    "supraspinatus",
    "infraspinatus_superior",
    "infraspinatus_inferior",
    "teres_minor",
    "subscapularis_superior",
    "subscapularis_middle",
    "subscapularis_inferior",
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
    // The front of the deltoid turns it inward at the side, turned in and
    // turned 40 degrees out: its internal-rotation moment arm grows with
    // external rotation in measured shoulders (hik2019, of kuechle2000 and
    // schwartz2013). Shoulder round 2 freed it from the humeral neck and
    // dropped the check at 40 degrees out, where its line lay on the axis;
    // shoulder round 3 winds it round the humerus's shaft at its insertion
    // and restores the check (`the_front_of_the_deltoid_turns_the_arm_inward_across_rotation`).
    check(
        "deltoid_clavicular",
        "shoulder_rotation",
        1.0,
        &[-40.0, 0.0, 30.0],
        side,
    )?;
    for muscle in [
        "subscapularis_superior",
        "subscapularis_middle",
        "subscapularis_inferior",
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
    for muscle in [
        "infraspinatus_superior",
        "infraspinatus_inferior",
        "teres_minor",
        "deltoid_spinal",
    ] {
        check(muscle, "shoulder_rotation", -1.0, &[-20.0, 0.0, 30.0], side)?;
    }
    // The long head of biceps runs over the head of the humerus and down
    // its groove: held where the groove begins and at the head's lower end
    // (issue I54; `biceps_long_head.rs` checks the way it runs).
    let biceps = arm.muscle("biceps_long").ok_or("no biceps")?;
    let points = &arm.definition.muscles[biceps].points;
    assert_eq!(points.len(), 4);
    assert!(points[1..3].iter().all(|p| p.body == "humerus"));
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
    let (wrong_way, far) = ackland_comparison(&Arm::atlas_as_drawn(Tendon::Rigid)?)?;
    assert_eq!(wrong_way, EXPECTED_WRONG_WAY, "{wrong_way:?}");
    assert_eq!(far, EXPECTED_FAR, "{far:?}");
    Ok(())
}

/// Ackland et al. 2008's thirty largest moment arms against the model's at
/// the same angles: the comparisons with the other sign (where the measured
/// arm is 10 mm or more) and those more than 20 mm away.
fn ackland_comparison(arm: &Arm) -> Result<(Vec<String>, Vec<String>), Box<dyn Error>> {
    let table = measurements("a_ackland2008_table1_shoulder_moment_arm_extrema.csv")?;
    // Shoulder round 3: infraspinatus and subscapularis are modelled in
    // the parts Ackland measured.
    let parts: [(&str, &str, &[&str]); 17] = [
        ("deltoid", "anterior", &["deltoid_clavicular"]),
        ("deltoid", "middle", &["deltoid_acromial"]),
        ("deltoid", "posterior", &["deltoid_spinal"]),
        ("supraspinatus", "anterior", &["supraspinatus"]),
        ("supraspinatus", "posterior", &["supraspinatus"]),
        ("infraspinatus", "superior", &["infraspinatus_superior"]),
        ("infraspinatus", "inferior", &["infraspinatus_inferior"]),
        ("subscapularis", "superior", &["subscapularis_superior"]),
        ("subscapularis", "middle", &["subscapularis_middle"]),
        ("subscapularis", "inferior", &["subscapularis_inferior"]),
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
                mean_arm(arm, model, coordinate, at_largest)?,
                mean_arm(arm, model, coordinate, at_smallest)?,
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
    Ok((wrong_way, far))
}

/// Of the thirty-four comparisons, the two in which the model's moment arm
/// has the opposite sign to the measured one at the angle where the
/// measured one is largest (and 10 mm or more).
///
/// - The front of the deltoid at 120° of flexion acted the other way until
///   shoulder round 2: held at the humeral neck, its line passed behind the
///   joint there. Freed, it flexes with 21 mm (40 measured).
/// - The upper infraspinatus at 28° of abduction acted the other way until
///   shoulder round 3 split infraspinatus and subscapularis into the parts
///   Ackland measured: its own line abducts with 8.6 mm (13.4 measured).
/// - The middle and lower subscapularis at the start of flexion: measured
///   24.2 and 10.4 mm of flexion leverage, the model -1.8 and -11.6 mm. All
///   three subscapularis parts are measured to flex the arm there, with
///   arms larger than the head's radius; the model's lines lie on the head
///   and the lower two pass below its centre.
const EXPECTED_WRONG_WAY: [&str; 2] = [
    "subscapularis middle flexion",
    "subscapularis inferior flexion",
];
/// The ten in which the model's moment arm is more than 20 mm from the
/// measured one at the angle where the measured one is largest.
///
/// - Supraspinatus and the three parts of subscapularis in flexion at the
///   start of the movement: the measured arms are 10 to 44 mm, more than
///   the radius of the head of the humerus (22.9 mm on the atlas) that the
///   model's tendons lie on, for all but the lowest; the model gives 12 mm
///   and 5 to -12 mm.
/// - The upper pectoralis major: 35 mm of abduction leverage at 120° where
///   11 mm was measured, and 14 mm of flexion leverage at 71° where 54 mm
///   was measured.
/// - The lower pectoralis major and the two lower bundles of latissimus
///   dorsi in flexion: 35 to 44 mm of extension leverage where 8 to 11 mm
///   was measured. These are the muscles from the trunk, whose model paths
///   run from one point on the trunk and stand well off the fixed shoulder
///   blade as the arm rises; in the specimens the shoulder blade turned
///   with the arm.
const EXPECTED_FAR: [&str; 10] = [
    "supraspinatus anterior flexion",
    "supraspinatus posterior flexion",
    "subscapularis superior flexion",
    "subscapularis middle flexion",
    "subscapularis inferior flexion",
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
        ("infraspinatus_superior", "infraspinatus"),
        ("infraspinatus_inferior", "infraspinatus"),
        ("teres_minor", "teres minor"),
        ("subscapularis_superior", "subscapularis"),
        ("subscapularis_middle", "subscapularis"),
        ("subscapularis_inferior", "subscapularis"),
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
    let (abduction, adduction) = holzbaur_ratios(Girdle::Fixed)?;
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

/// The mean ratios of the model's to the measured abduction and adduction
/// moments of Holzbaur et al. 2007's five men, the model scaled to each.
fn holzbaur_ratios(girdle: Girdle) -> Result<(f64, f64), Box<dyn Error>> {
    holzbaur_ratios_about(girdle, Leverage::Coordinate)
}

/// How a muscle's leverage is counted in a strength comparison (shoulder
/// round 6, item 3).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leverage {
    /// About the shoulder coordinate, the rhythm's turn of the shoulder
    /// blade included ([`biomech_arm::strength::strength`]).
    Coordinate,
    /// About the glenohumeral joint with the girdle held at the rhythm's
    /// posture, as a dynamometer holding the arm measures
    /// ([`biomech_arm::strength::glenohumeral_strength`]).
    Glenohumeral,
}

fn strength_by(
    leverage: Leverage,
    arm: &Arm,
    coordinate: &str,
    q: &DVector<f64>,
) -> Result<(f64, f64), Box<dyn Error>> {
    Ok(match leverage {
        Leverage::Coordinate => strength_as(arm, coordinate, q, Protocol::Shoulder)?,
        Leverage::Glenohumeral => {
            biomech_arm::strength::glenohumeral_strength(arm, coordinate, q, Protocol::Shoulder)?
        }
    })
}

fn holzbaur_ratios_about(girdle: Girdle, leverage: Leverage) -> Result<(f64, f64), Box<dyn Error>> {
    holzbaur_ratios_with(girdle, leverage, &|_| {})
}

/// [`holzbaur_ratios_about`] with the arm changed by `adjust` before it is
/// scaled to each man (shoulder round 7's robustness checks).
fn holzbaur_ratios_with(
    girdle: Girdle,
    leverage: Leverage,
    adjust: Adjust,
) -> Result<(f64, f64), Box<dyn Error>> {
    let table = measurements("c_holzbaur2007mom_table1_max_isometric_moments.csv")?;
    let (mut abduction_ratios, mut adduction_ratios) = (Vec::new(), Vec::new());
    println!("man: model abduction | measured | ratio; model adduction | measured | ratio (N·m)");
    for man in table.iter().filter(|row| {
        row.get("sex").map(String::as_str) == Some("male")
            && row.get("statistic").map(String::as_str) == Some("individual")
    }) {
        let arm = study_arm(
            girdle,
            number(man, "height_m")?,
            number(man, "body_mass_kg")?,
            adjust,
        )?;
        let q = pose(&arm, &[("shoulder_abduction", 60.0)])?;
        let (abduction, adduction) = strength_by(leverage, &arm, "shoulder_abduction", &q)?;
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
    Ok((abduction, adduction))
}

/// The model's shoulder abduction and adduction strength as a fraction of
/// the measured men's, held to what was found so that a change either way
/// is noticed.
///
/// In abduction the model holds half of what the men did (0.48). Its
/// abductors at 60° are the middle of the deltoid and supraspinatus; the
/// front of the deltoid, which abducts with 20 to 30 mm in measured
/// shoulders at that height, has 7 mm in the model. Since shoulder round 3
/// the deltoid has its measured share of the shoulder's muscles
/// (holzbaur2007vol; 1.19 times the atlas's) and supraspinatus too (1.49
/// times); before, 0.44.
///
/// Re-pinned in shoulder round 6 (a window on the model's value, which moved
/// towards the measurement): the deltoid's parts at their measured shares of
/// its cross-section (27 / 47 / 25 per cent, front / middle / rear, in place
/// of the atlas's 21 / 32 / 47) give 0.62, so the window 0.4-0.6 becomes
/// 0.55-0.75. The like-for-like check pools this study with Hughes's
/// (`shoulder_strength_against_every_study_pooled_by_subjects`).
const ABDUCTION_BAND: (f64, f64) = (0.55, 0.75);
/// In adduction it holds 0.93 of what they did (1.27 before shoulder round
/// 3): the atlas pectoralis major, 469 cm³ against 290 (SD 169) in ten
/// living adults and 4.0 SD above its measured share of the shoulder's
/// muscles, now has that share (0.57 times the atlas's).
///
/// Shoulder round 6: 1.04 (1.20 before). The two-joint arm muscles are
/// driven at a judged 0.3 in a shoulder test (the long head of triceps gave
/// 15.7 of 88.6 N·m at 0.96).
const ADDUCTION_BAND: (f64, f64) = (0.8, 1.1);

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

/// Viscous damping of the lumped grasp, when the hand holds the weight in
/// it: chosen, as in the grasp's own curl (`tests/grasp.rs`).
const GRASP_DAMPING: f64 = 0.2;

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
    /// Energy the force elements' damping took (the grasp's handle, whose
    /// squeeze follows the load since grasp round 3), joules.
    elements_lost: f64,
    gained: f64,
    raised: f64,
    tendon_gained: f64,
    /// Energy gained by the passively stretched fibres (and the girdle's
    /// capsule lines), joules: with the moving girdle it is large and
    /// negative (shoulder round 3).
    passive_gained: f64,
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
        // Since R26a no test reads `strayed` itself; the message carries it.
        let largest = self.strayed.iter().fold(0.0_f64, |m, s| m.max(s.abs()));
        write!(
            f,
            "the run stopped at {:.3} s, its step too small, a joint having strayed {:.1}°",
            self.time,
            largest.to_degrees()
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
    whole_arm_with(tendon, tendons_as_stretched, Girdle::Fixed, WHOLE_RUN)
}

/// The move and the hold after it: 1.5 s and 0.5 s.
const WHOLE_RUN: f64 = 2.0;

/// [`whole_arm`] with the shoulder girdle assembled as `girdle` says, run
/// for the first `until` seconds.
fn whole_arm_with(
    tendon: Tendon,
    tendons_as_stretched: bool,
    girdle: Girdle,
    until: f64,
) -> Result<WholeArmRun, Box<dyn Error>> {
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    const TARGET: [(&str, f64); 7] = [
        ("shoulder_flexion", 50.0),
        ("shoulder_abduction", 20.0),
        ("shoulder_rotation", 20.0),
        ("elbow_flexion", 80.0),
        ("forearm_pronation", 30.0),
        ("wrist_flexion", -15.0),
        ("wrist_deviation", 5.0),
    ];
    let (duration, hold) = (1.5, 0.5);
    // The kilogram in the lumped grasp's handle, held by friction (the
    // default since grasp round 2: the grasp is an eighth coordinate, held
    // closed on the handle by the finger muscles), or welded to the hand
    // with `KENOMA_HAND=welded`. The squeeze is planned on the fixed girdle.
    let planned = |arm: &Arm, t: f64| -> Result<DVector<f64>, biomech_arm::ArmError> {
        let place = |angles: &[(&str, f64)]| {
            pose(arm, angles).map_err(|error| biomech_arm::ArmError::Grasp(error.to_string()))
        };
        Ok(Target::minimum_jerk(&place(&[])?, &place(&TARGET)?, duration, t).q)
    };
    let (definition, grip) = common::hand::holding_weight(
        definition,
        1.0,
        planned,
        &common::hand::every_10_ms(duration + hold),
        duration,
    )?;
    let arm = Arm::assemble_with(definition, tendon, girdle)?;
    // The grasp's target follows the planned squeeze (grasp round 3).
    let steer = common::hand::Steer::new(&grip, &arm)?;
    let dof = arm.coordinates.len();
    assert_eq!(
        dof,
        if common::hand::hand() == common::hand::Hand::Grasp {
            8
        } else {
            7
        }
    );
    let from = pose(&arm, &[])?;
    let to = pose(&arm, &TARGET)?;
    // With rigid tendons the choice changes nothing.
    // The fibres are reckoned at the speed the target gives their paths
    // (hand round H2t): reckoned at the joints' own speed, the controller
    // undid the fibres' force-velocity damping of the error one horizon
    // late, which on the light wrist-deviation joint, held between the
    // co-contracting finger flexors and wrist extensors, acted as an inertia
    // several times its own. Since H2s's measured interossei lever (FDS and
    // FDP carrying more of the grasp) wrist deviation then swung about 0.4°
    // either way, 1.4 times a second, to the end of the hold (still moving
    // at the end of all three held-kilogram runs). With a 10 ms horizon it
    // settled and with 40 ms it ran 20° off; with the fibres at the target
    // speed it settles with either (hand-h2t.md, section 1).
    let tracking = Tracking::critically_damped(20.0, 0.02).with_fibres_at_the_target_speed();
    let tracking = if tendons_as_stretched {
        tracking.with_tendons_as_stretched()
    } else {
        tracking
    };
    let model = arm.model.clone().with_damping(DVector::from_iterator(
        dof,
        DAMPING
            .iter()
            .copied()
            .chain(std::iter::repeat(GRASP_DAMPING))
            .take(dof),
    ))?;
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
        let guess = model.pack(&from, &DVector::zeros(dof), &holding, &balanced(&holding)?)?;
        let still = Target::hold(from.clone());
        let first = model.track_ahead(&guess, &still, &still, tracking)?;
        println!(
            "holding the weight at the side: shortfall {:?} N·m",
            first.shortfall.as_slice()
        );
        holding = first.wanted_activations;
    }
    let start = model.pack(&from, &DVector::zeros(dof), &holding, &balanced(&holding)?)?;

    let n = start.len();
    let mut augmented = DVector::zeros(n + 3);
    augmented.rows_mut(0, n).copy_from(&start);
    let mut shortfall = vec![0.0_f64; dof];
    // Each pose's muscle paths are found once, for both calls and for the
    // Jacobian's columns that leave the pose unchanged.
    let mut paths = PathMemo::new(&model);
    let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let state = y.rows(0, n).into_owned();
        let target = steer.apply(Target::minimum_jerk(&from, &to, duration, t), t);
        let ahead = steer.apply(
            Target::minimum_jerk(&from, &to, duration, t + tracking.activation_horizon),
            t + tracking.activation_horizon,
        );
        let command = paths.track_ahead(&state, &target, &ahead, tracking)?;
        for (joint, largest) in shortfall.iter_mut().enumerate() {
            *largest = largest.max(command.shortfall[joint].abs());
        }
        let evaluation = paths.evaluate(&state, &command.excitations)?;
        let mut dy = DVector::zeros(n + 3);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.active_power;
        dy[n + 1] = evaluation.damping_power;
        dy[n + 2] = evaluation.element_dissipation;
        Ok(dy)
    };
    let mut strayed = vec![0.0_f64; dof];
    let mut activation = vec![0.0_f64; count];
    let mut strain = vec![(f64::INFINITY, f64::NEG_INFINITY); count];
    let mut fibre = vec![(f64::INFINITY, f64::NEG_INFINITY); count];
    let started = std::time::Instant::now();
    let mut reported = 0.0;
    println!("{tendon:?} tendons. time, s: each joint's angle minus its target, degrees");
    let mut observe = |t: f64, y: &DVector<f64>| {
        let target = steer.apply(Target::minimum_jerk(&from, &to, duration, t), t);
        if t >= reported {
            let errors: Vec<String> = (0..dof)
                .map(|joint| format!("{:+.2}", (y[joint] - target.q[joint]).to_degrees()))
                .collect();
            println!("{t:.3}: {}", errors.join(" "));
            reported += 0.05;
        }
        for (joint, largest) in strayed.iter_mut().enumerate() {
            *largest = largest.max((y[joint] - target.q[joint]).abs());
        }
        let state = y.rows(0, n).into_owned();
        let activations = &state.as_slice()[2 * dof..2 * dof + count];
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
        until,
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
    // The grasp's last target is where the planned squeeze ends.
    let last = steer.apply(Target::hold(to.clone()), duration + hold).q;
    let run = WholeArmRun {
        strayed,
        ended: (0..dof).map(|joint| end[joint] - last[joint]).collect(),
        end_speed: (0..dof).map(|joint| end[dof + joint]).collect(),
        shortfall,
        work: end[n],
        lost: end[n + 1],
        elements_lost: end[n + 2],
        gained: after.total() - before.total(),
        raised: after.gravitational - before.gravitational,
        tendon_gained: after.tendon - before.tendon,
        passive_gained: after.passive_fibre - before.passive_fibre,
        activation,
        strain,
        fibre,
        muscles: model.muscles().iter().map(|m| m.name.clone()).collect(),
        names,
    };
    for joint in 0..dof {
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
         handle damping {:.2e} J, unaccounted {:.2e} J; {} steps in {:.1} s",
        run.work,
        run.lost,
        run.gained,
        run.raised,
        after.passive_fibre - before.passive_fibre,
        run.tendon_gained,
        run.elements_lost,
        run.gained - (run.work - run.lost - run.elements_lost),
        work_done.accepted_steps,
        started.elapsed().as_secs_f64()
    );
    let mut hardest: Vec<usize> = (0..count).collect();
    hardest.sort_by(|a, b| run.activation[*b].total_cmp(&run.activation[*a]));
    println!("largest activation reached:");
    println!(
        "largest energy flow {:.3} J (the fibres' work {:.3} J)",
        [
            run.work,
            run.lost,
            run.elements_lost,
            run.gained,
            run.raised,
            run.passive_gained,
            run.tendon_gained
        ]
        .iter()
        .fold(0.0_f64, |most, flow| most.max(flow.abs())),
        run.work
    );
    for &muscle in hardest.iter().take(8) {
        println!("    {} {:.2}", run.muscles[muscle], run.activation[muscle]);
    }
    Ok(run)
}

/// The largest activation of the muscles of the fingers and the wrist, for
/// comparing the grasp with the welded hand (grasp round 2).
fn print_hand_muscles(run: &WholeArmRun) {
    let picked = [
        "flexor_digitorum_superficialis",
        "flexor_digitorum_superficialis_ulnar",
        "flexor_digitorum_profundus",
        "interossei",
        "extensor_digitorum",
        "extensor_carpi_radialis_longus",
        "extensor_carpi_radialis_brevis",
        "extensor_carpi_ulnaris",
        "flexor_carpi_radialis",
        "flexor_carpi_ulnaris",
    ];
    println!("largest activation of the hand's and wrist's muscles:");
    for (index, name) in run.muscles.iter().enumerate() {
        if picked.iter().any(|wanted| name.starts_with(wanted)) {
            println!("    {name} {:.3}", run.activation[index]);
        }
    }
}

/// The checks both runs pass.
fn check_whole_arm(run: &WholeArmRun, ended: f64) {
    for joint in 0..run.names.len() {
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
    // The account's error is measured against the largest energy that flows
    // through it: the fibres' work, the damping's and the handle's losses,
    // the arm's gain or any of its parts (raising the arm and the weight,
    // the passively stretched fibres, the tendons). Before the cleanup pass
    // of 2026-11-19 it was measured against the fibres' work alone, which is
    // ill-conditioned: with the moving girdle the passively stretched fibres
    // give back 12.5 J, gravity takes 11.5 J, and the active fibres' net
    // work is -0.16 J, so the bound was negative and no run could pass. In
    // the other runs the fibres' work is the largest flow, so the bound is
    // the same as before there.
    let largest_flow = [
        run.work,
        run.lost,
        run.elements_lost,
        run.gained,
        run.raised,
        run.passive_gained,
        run.tendon_gained,
    ]
    .iter()
    .fold(0.0_f64, |most, flow| most.max(flow.abs()));
    assert!(
        // The grasp's handle damping (grasp round 3) is part of the account.
        (run.gained - (run.work - run.lost - run.elements_lost)).abs() < 5e-6 * largest_flow,
        "gained {} J, fibre work {} J, damping loss {} J, handle {} J",
        run.gained,
        run.work,
        run.lost,
        run.elements_lost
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
    //
    // Since grasp round 2 the kilogram is held in the grasp's handle by
    // friction: the finger muscles hold the fingers closed on it, the wrist
    // muscles balance their pull at the wrist, and the fingers curl round
    // the handle. The welded hand's numbers (`KENOMA_HAND=welded`) follow.
    // Since grasp round 3 the squeeze follows the load (R19b's grip law,
    // μ 0.45, 27 N/mm): 10.10 and 9.23 J at grasp round 2's constant one.
    // Shoulder round 3 (the shoulder's muscles at their measured shares,
    // infraspinatus and subscapularis in parts, the front deltoid round the
    // humerus's shaft): before it 0.37°, 10.10, 9.23 J; infraspinatus 0.60,
    // the middle and front of the deltoid 0.73 and 0.60. Re-measured with
    // both rounds merged.
    let grasped = Quoted {
        // 0.39° and 9.03 J before carpus round 2 seated the hand and hung
        // it from the proximal row.
        // Re-measured in the cleanup pass of 2026-11-19 (58.7 N/cm², the
        // deactivation time 0.075 s); before it 0.43°, 9.90 and 9.04 J, 0.53, 0.53 and 0.68.
        // Shoulder round 4 (subscapularis on its measured footprint): before
        // it 0.38°, 9.50 and 8.63 J, 0.46, 0.47 and 0.59.
        // Shoulder round 5 (infraspinatus on its measured footprint): before
        // it 0.37°, 9.67 and 8.81 J, 0.48, 0.50 and 0.60.
        // Shoulder round 6 (the two-joint muscles' judged activation does not
        // enter this task; the head-and-neck wrap of subscapularis and the
        // lower infraspinatus, and the deltoid's measured part shares): before
        // it 0.38°, 0.01°, 9.46 and 8.59 J, tendons 0.0 J,
        // 0.47, 0.49, 0.61.
        // Re-measured with carpus round 3, joint rounds 11 and 12 and tissue
        // round 17 merged into shoulder round 6. Joint round 15 (the ulna
        // shortened 3.85 mm, the carpus and hand re-seated with it): before
        // it 0.36°, 8.87 and 8.00 J; its weighted fit (the ulnar head seated
        // in the notch): before it 0.35°, 8.88 and 8.02 J. Joint round 16
        // (the seat re-fitted, the olecranon's beak extended; quotes of the
        // model, re-pinned): before it 0.37° and 8.92 J. Merged with the
        // forearm share round and tissue round 19: before it 0.36°, 0.01°,
        // 8.93 and 8.06 J. R26a (the forearm's fibre lengths pooled over the
        // sarcomere-normalised cadaver series; quotes of the model,
        // re-pinned): before it 0.41°, 0.02°, 8.87 and 8.00 J. R26b
        // (pronator teres pooled to 6.00 cm; quotes of the model,
        // re-pinned): before it 0.42°, 8.85 and 7.99 J. Carpus round 4
        // (ECU held in its groove on the ulnar head; quotes of the model,
        // re-pinned): before it 0.41°, 0.05°, 8.88 and 8.01 J. Passive round
        // M1 (persad2021's passive curve, the measured operating lengths of
        // triceps, biceps and brachioradialis, the deactivation time
        // re-fitted to 0.063 s; quotes of the model, re-pinned): before it
        // 0.39°, 0.06°, 8.85 and 7.99 J, infraspinatus 0.45. The arm gains
        // more because its relaxed muscles store and give back far less
        // passive energy on the softer curve. Carpus round 7 (the pisiform
        // turned as measured and re-seated on the Brown carpal database,
        // which re-sets flexor carpi ulnaris's tendon; quotes of the model,
        // re-pinned): before it 0.10° (0.0911 with the measured pisiform on
        // the atlas seat). Hand round H2k (the thumb ray seated on the
        // trapezium, its four long tendons moved with it; quotes of the
        // model, re-pinned): before it 0.41° and 0.09°. Hand round H2p (H1's
        // lumped interossei on H2's rule, so FDS and FDP carry less of the
        // grasp; quotes of the model, re-pinned): before it 0.40° and 0.07°.
        // Hand round H2r (the long finger flexors' measured wrist levers,
        // their operating length at maximal effort and H1's PIP and DIP
        // excursion; quotes of the model, re-pinned): before it 0.05°.
        // Hand rounds H2s and H2t (the interossei on their measured lever;
        // the fibres reckoned at the target's speed, which damps the wrist's
        // swing; quotes of the model, re-pinned): before them 0.35° and
        // 0.04°.
        // Own-mesh stage 4b (the measured elbow attachments: the forearm
        // extensors' origins on `bernholt2020`'s footprints, pronator
        // teres's at `frangiamore2018`'s centre, the triceps's and biceps's
        // measured insertions; quotes of the model, re-pinned in quotes lane
        // Q2, 2026-11-30): before it 0.24°, 11.40 and 10.53 J, the middle
        // and front deltoid 0.39 and 0.51.
        // Own-mesh stage 9 (the shoulder's measured sites the default,
        // `[shoulder_sites]` `shaft`, `head` and `origins`; quotes of the
        // model, re-pinned, 2026-12-02): before it 11.41 and 10.54 J, the
        // upper infraspinatus 0.46 and the middle deltoid 0.38.
        // Own-mesh stage 11 (the biceps's and the long triceps's measured
        // scapular origins, `arm_origins`; quotes of the model, re-pinned,
        // 2026-12-02): before it 0.23°, 11.40 and 10.53 J, the upper
        // infraspinatus 0.57, the middle deltoid 0.40 and the front deltoid
        // 0.49. The biceps heads raise the arm forward less (flexion levers
        // 1.0 and 23.9 mm at 0°, were 4.2 and 24.4), so the deltoid does
        // more.
        // Issue I54 (the biceps's long head over the humeral head, both
        // heads' tendons set with the shoulder blade turning; quotes of the
        // model, re-pinned, 2026-12-23): before it 0.24°, 11.53 and 10.66 J
        // and the middle deltoid 0.42 (0.41 now).
        strayed: 0.28,
        ended: 0.02,
        work: 10.93,
        lost: 0.87,
        gained: 10.06,
        tendons: 0.0,
        activations: [
            ("infraspinatus_superior", 0.59),
            // 0.54 and 0.69 before carpus round 2; 0.38 before joint round
            // 16; 0.39 before own-mesh stage 4b; 0.38 before own-mesh
            // stage 9; 0.40 before own-mesh stage 11.
            ("deltoid_acromial", 0.41),
            // 0.49 before joint round 15; 0.50 before R26b. Hand round H2r
            // (quotes of the model, re-pinned): 0.504 now, 0.51 before it.
            // Hand rounds H2s and H2t (quotes of the model, re-pinned):
            // 0.511, 0.504 before them. 0.51 before own-mesh stage 4b; 0.49
            // before own-mesh stage 11 (0.509 now).
            ("deltoid_clavicular", 0.51),
        ],
    };
    let welded = Quoted {
        // 9.90 J with the ulna and radius sharing one centre of mass (until
        // the line-model round wrist-hand gave each its own bone); 9.88 and
        // 9.01 J before that round held the wrist tendons under their
        // retinacula; 9.85 and 8.98 before round P17's 85 mm medial head of
        // triceps. 0.30°, 9.89 and 9.03 J before shoulder round 2 freed the
        // front of the deltoid from the humeral neck; with that round, 0.30°,
        // 9.91 and 9.04 J before tissue round 14 set the elbow muscles at
        // their measured shares.
        // 0.35°, 0.01°, 10.16 and 9.29 J before shoulder round 3.
        // Re-measured in the cleanup pass of 2026-11-19 (58.7 N/cm², the
        // deactivation time 0.075 s); before it 0.34°, 9.96 and 9.09 J, 0.54, 0.54 and 0.69.
        // Shoulder round 4 (subscapularis on its measured footprint): before
        // it 0.30°, 9.57 and 8.70 J, 0.46, 0.47 and 0.60.
        // Shoulder round 5 (infraspinatus on its measured footprint): before
        // it 0.34°, 9.74 and 8.87 J, 0.48, 0.50 and 0.60.
        // Shoulder round 6 (the two-joint muscles' judged activation does not
        // enter this task; the head-and-neck wrap of subscapularis and the
        // lower infraspinatus, and the deltoid's measured part shares): before
        // it 0.31°, 0.01°, 9.52 and 8.65 J, tendons 0.0 J,
        // 0.47, 0.49, 0.61.
        // Re-measured with carpus round 3, joint rounds 11 and 12 and tissue
        // round 17 merged into shoulder round 6.
        strayed: 0.31,
        ended: 0.01,
        work: 8.93,
        lost: 0.87,
        gained: 8.07,
        tendons: 0.0,
        // Infraspinatus 0.80, the middle and front of the deltoid 0.68 and
        // 0.56 before shoulder round 2; 0.61, 0.76 and 0.65 after it, before
        // tissue round 14.
        activations: [
            // 0.74 before line-model round 2 (wrist) divided the forearm's
            // soft tissue by the anatomy; 0.60, 0.73 and 0.60 before
            // shoulder round 3.
            ("infraspinatus_superior", 0.45),
            ("deltoid_acromial", 0.38),
            ("deltoid_clavicular", 0.50),
        ],
    };
    print_hand_muscles(&run);
    if common::hand::hand() == common::hand::Hand::Grasp {
        // "The two radial extensors of the wrist hold it against them":
        // the chapter quotes their largest activations, 0.19 and 0.12 since
        // passive round M1 (pinned in Q1, 2026-11-29; 0.13 to 0.15 before).
        // Hand round H2p (H1's lumped interossei on H2's rule, so FDS and
        // FDP, which the wrist's extensors balance, carry less; quotes of the
        // model, re-pinned): 0.16 and 0.10, 0.19 and 0.12 before it.
        // Hand rounds H2s and H2t (the interossei on their measured 2.57 mm
        // lever, so FDS and FDP carry more of the grasp; the fibres
        // reckoned at the target's speed; quotes of the model, re-pinned):
        // 0.22 and 0.15, 0.16 and 0.10 before them.
        // Own-mesh stage 4b (ECRB's origin on `bernholt2020`'s footprint, so
        // it now lengthens a little as the elbow bends; quotes of the model,
        // re-pinned in quotes lane Q2, 2026-11-30): ECRB 0.145, printed
        // 0.14; 0.15 before it.
        // Elbow round E2 (ECRB's line from the proximal point of its
        // measured footprint, bending the elbow a little again; quotes of
        // the model, re-pinned, 2026-11-30): ECRB 0.147, printed 0.15.
        for (name, quoted) in [
            ("extensor_carpi_radialis_longus", 0.22),
            ("extensor_carpi_radialis_brevis", 0.15),
        ] {
            let index = run
                .muscles
                .iter()
                .position(|muscle| muscle == name)
                .ok_or(name)?;
            let found = run.activation[index];
            assert_eq!(format!("{found:.2}"), format!("{quoted:.2}"), "{name}");
        }
    }
    check_quoted(
        &run,
        if common::hand::hand() == common::hand::Hand::Grasp {
            &grasped
        } else {
            &welded
        },
    )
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
    // Shoulder round 6: 0.26 J with the grasp (0.31 welded), the deltoid's
    // parts at their measured shares pulling the arm with less stretch;
    // the floor, a window on the model's value, is 0.2.
    assert!(run.tendon_gained > 0.2, "{}", run.tendon_gained);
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
    // decision, 2026-11-18). Passive round M1 (a window of the model,
    // re-pinned): the triceps' operating length is the measured 0.789 at
    // 10° (0.75 before), so its fibres run from 0.751 to 1.050 of optimal
    // and the upper limit is 1.06. Elbow round E4 (a window of the model,
    // re-pinned): the triceps wraps the olecranon on the ulna, its lever
    // falling with flexion, so the medial head's tendon slack length is
    // 21.5 mm (20.3 before) and its fibres run from 0.743 to 1.127 of
    // optimal; the upper limit is 1.13.
    let medial = run
        .muscles
        .iter()
        .position(|name| name == "triceps_medial")
        .ok_or("no medial head of triceps")?;
    let (strain, fibre) = (run.strain[medial], run.fibre[medial]);
    assert!(strain.0 > 0.0 && strain.1 < 0.01, "{strain:?}");
    assert!(fibre.0 > 0.7 && fibre.1 < 1.13, "{fibre:?}");
    // The numbers the chapter quotes for this run.
    // Since modelling round M-A and the I47 fix round's reckoning of each
    // tendon as stretching at its present rate (before M-A: 1.06°, 0.16°,
    // 11.70, 0.87, 10.83 and 0.68 J, 0.82, 0.71 and 0.60; after M-A with
    // the tendons reckoned as held still, the wrist still swinging: 2.18°,
    // 0.28°, 10.52, 0.87, 9.65 and 0.47 J, 0.79, 0.68, 0.56); the chapter
    // is to follow.
    //
    // Since grasp round 2, held in the grasp (see the rigid run); the
    // welded hand's numbers follow.
    let grasped = Quoted {
        // 0.25° before line-model round 2 (wrist) divided the forearm's soft
        // tissue by the anatomy.
        // 10.72, 9.85 and 0.49 J at grasp round 2's constant squeeze, before
        // grasp round 3's grip law.
        // 0.26°, 10.72, 9.85 and 0.49 J, and 0.59, 0.73, 0.60, before
        // shoulder round 3. Re-measured with both rounds merged.
        // 0.32°, 10.49 and 9.62 J before carpus round 2 seated the hand and
        // hung it from the proximal row.
        // Re-measured in the cleanup pass of 2026-11-19 (58.7 N/cm², the
        // deactivation time 0.075 s); before it 0.31°, 10.50, 9.64 and 0.49 J, 0.52, 0.54 and 0.68.
        // Shoulder round 4 (subscapularis on its measured footprint): before
        // it 0.26°, 10.05, 9.18 and 0.40 J, 0.45, 0.47 and 0.60.
        // Shoulder round 5 (infraspinatus on its measured footprint): before
        // it 0.32°, 0.03°, 10.23 and 9.36 J, 0.47, 0.50 and 0.60.
        // Shoulder round 6 (the two-joint muscles' judged activation does not
        // enter this task; the head-and-neck wrap of subscapularis and the
        // lower infraspinatus, and the deltoid's measured part shares): before
        // it 0.30°, 0.04°, 10.04 and 9.17 J, tendons 0.41 J,
        // 0.46, 0.49, 0.61.
        // Re-measured with carpus round 3, joint rounds 11 and 12 and tissue
        // round 17 merged into shoulder round 6. Joint round 13 (the ulna
        // shortened 1.70 mm, its muscles carried): before it 9.35 and 8.48 J.
        // Joint round 15 (3.85 mm, the carpus and hand re-seated): before it
        // 0.33° and tendons 0.26 J; its weighted fit: before it 0.32°, 0.01°,
        // 9.34 and 8.47 J.
        // Joint round 16 merged with the forearm share round and tissue round
        // 19: before it 0.02°, 9.38 and 8.51 J. R26a (the forearm's fibre
        // lengths pooled; quotes of the model, re-pinned): before it 0.01° and
        // 9.32 J. R26b (pronator teres pooled to 6.00 cm; quotes of the
        // model, re-pinned): before it 0.30°, 0.03° and 9.31 J. Carpus round
        // 4 (ECU held in its groove on the ulnar head; quotes of the model,
        // re-pinned): before it 9.32 and 8.45 J. Passive round M1
        // (persad2021's passive curve, the measured operating lengths of
        // triceps, biceps and brachioradialis, the deactivation time 0.063 s;
        // quotes of the model, re-pinned): before it 0.29°, 0.02°, 9.31, 8.44
        // and 0.23 J, the middle deltoid 0.38. Carpus round 7 (the measured
        // and re-seated pisiform; quotes of the model, re-pinned): before it
        // 0.06°. Hand round H2k (the thumb ray seated on the trapezium, its
        // four long tendons moved with it; quotes of the model, re-pinned):
        // before it 0.44°, 0.05°, 11.01 and 0.40 J. Hand round H2p (H1's
        // lumped interossei on H2's rule, 6.71 -> 9.20 cm2 and 25 -> 32.0 mm,
        // so FDS and FDP carry less of the grasp; quotes of the model,
        // re-pinned): before it 0.43° and 0.02°. Hand round H2r (the long
        // finger flexors' measured wrist levers and operating lengths; quotes
        // of the model, re-pinned): before it 0.44°. Hand rounds H2s and
        // H2t (the interossei on their measured lever; the fibres reckoned
        // at the target's speed, which damps the wrist's swing; quotes of
        // the model, re-pinned): before them 0.42°, 0.01°, 11.87, 11.00 and
        // 0.39 J.
        // Own-mesh stage 4b (the measured elbow attachments; quotes of the
        // model, re-pinned in quotes lane Q2, 2026-11-30): before it 0.02°,
        // 11.89, 11.02 and 0.41 J, the middle and front deltoid 0.39 and
        // 0.50.
        // Elbow round E2 (ECRB's line from the proximal point of its
        // measured footprint; quotes of the model, re-pinned, 2026-11-30):
        // before it 0.03° at the end and 11.06 J gained.
        // Own-mesh stage 9 (the shoulder's measured sites the default;
        // quotes of the model, re-pinned, 2026-12-02): before it 0.20°,
        // 11.92, 11.05 and 0.43 J, the upper infraspinatus 0.44 and the
        // middle deltoid 0.38.
        // Own-mesh stage 10 (pectoralis major's parts as fans of lines from
        // the deposit's trunk origins, `trunk_origins`; a quote of the
        // model, re-pinned, 2026-12-02): 0.2404° now, 0.23 before it.
        // Own-mesh stage 11 (the biceps's and the long triceps's measured
        // scapular origins, `arm_origins`; quotes of the model, re-pinned,
        // 2026-12-02): before it 0.24°, 11.94 and 11.07 J, tendons 0.46 J,
        // the upper infraspinatus 0.55, the middle deltoid 0.40 and the
        // front deltoid 0.49 (0.2266° now).
        // Issue I54 (as in the rigid run; re-pinned, 2026-12-23): before it
        // 0.23°, 12.05 and 11.19 J, tendons 0.48 J and the middle deltoid
        // 0.41 (0.40 now).
        strayed: 0.14,
        ended: 0.02,
        work: 11.73,
        lost: 0.87,
        gained: 10.86,
        // 0.24 before joint round 16 (the seat re-fitted, the olecranon's
        // beak extended). Elbow round E4 (the triceps wrapping the
        // olecranon on the ulna; a quote of the model, re-pinned): 0.44 J
        // before (0.434 now). 0.46 before own-mesh stage 11 (0.482 now).
        tendons: 0.36,
        activations: [
            ("infraspinatus_superior", 0.57),
            ("deltoid_acromial", 0.40),
            // 0.69 before carpus round 2.
            // 0.49 before joint round 15's weighted fit.
            ("deltoid_clavicular", 0.51),
        ],
    };
    let welded = Quoted {
        // 1.67°, 0.11°, 10.55, 9.68 and 0.47 J before the line-model round
        // wrist-hand held the wrist tendons under their retinacula; 10.51,
        // 9.65 and 0.46 J before round P17's 85 mm medial head of triceps.
        // 10.64 and 9.77 J with the ulna and radius sharing one centre of
        // mass, before the same round gave each its own bone. 1.57°, 0.08°,
        // 10.63, 9.76 and 0.54 J before shoulder round 2 freed the front of
        // the deltoid from the humeral neck; 1.69°, 0.07°, 10.52, 9.65 and
        // 0.41 J after it, before tissue round 14 found each tendon's rate of
        // stretch in the present pose (P21) and set the elbow muscles at
        // their measured shares. 0.32°, 10.81 J and a front deltoid of 0.61
        // before line-model round 2 (wrist) divided the forearm's soft tissue
        // by the anatomy.
        // 0.36°, 10.80, 9.94 and 0.52 J before shoulder round 3.
        // Re-measured in the cleanup pass of 2026-11-19 (58.7 N/cm², the
        // deactivation time 0.075 s); before it 0.46°, 10.60, 9.73 and 0.53 J, 0.52, 0.54 and 0.70.
        // Shoulder round 4 (subscapularis on its measured footprint): before
        // it 0.34°, 0.02°, 10.16, 9.29 and 0.44 J, 0.45, 0.47 and 0.60.
        // Shoulder round 5 (infraspinatus on its measured footprint): before
        // it 0.37°, 10.34, 9.47 and 0.45 J, 0.47, 0.50 and 0.60.
        // Shoulder round 6 (the two-joint muscles' judged activation does not
        // enter this task; the head-and-neck wrap of subscapularis and the
        // lower infraspinatus, and the deltoid's measured part shares): before
        // it 0.38°, 0.03°, 10.15 and 9.28 J, tendons 0.45 J,
        // 0.46, 0.50, 0.61.
        // Re-measured with carpus round 3, joint rounds 11 and 12 and tissue
        // round 17 merged into shoulder round 6.
        strayed: 0.36,
        ended: 0.02,
        work: 9.46,
        lost: 0.87,
        gained: 8.59,
        tendons: 0.31,
        // 0.78, 0.68, 0.56 before shoulder round 2; 0.60, 0.76, 0.65 after
        // it, before tissue round 14.
        activations: [
            ("infraspinatus_superior", 0.44),
            ("deltoid_acromial", 0.38),
            ("deltoid_clavicular", 0.49),
        ],
    };
    print_hand_muscles(&run);
    check_quoted(
        &run,
        if common::hand::hand() == common::hand::Hand::Grasp {
            &grasped
        } else {
            &welded
        },
    )
}

#[test]
fn the_whole_arm_moves_a_held_kilogram_with_the_moving_girdle() -> TestResult {
    // The same task with the girdle moving and the capsule's lines in
    // place: the driven girdle joints are workless constraints, so the
    // energy account must still close, and the controller must still hold
    // every joint to the motion.
    let run = whole_arm_with(Tendon::Rigid, true, Girdle::Rhythm, WHOLE_RUN)?;
    check_whole_arm(&run, 0.1);
    Ok(())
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
    //
    // R26a (a regression window of the model, not a measurement; re-pinned):
    // with extensor carpi ulnaris's fibres at the pooled sarcomere-normalised
    // 4.57 cm (4.1 before), the over-reckoning no longer runs away. The run
    // reaches its end with the wrist deviated 12.5° from its target towards
    // the thumb (strayed 15.0° at most), inside the wrist's range, as
    // before modelling round M-A it reached its end 8.2° off in flexion.
    // Until R26a it stopped at 1.78 s with wrist deviation more than 29° off.
    // Carpus round 4 (ECU held in its groove on the ulnar head; re-pinned):
    // it now ends 11.6° off, which is also the most it strays; until then it
    // ended 12.5° off and strayed 15.0°.
    // Passive round M1 (persad2021's passive curve, which at 1.4 to 1.5 of
    // optimal length pulls about half what the 0.6-strain curve did, so the
    // over-reckoning of a stretched relaxed extensor is smaller; re-pinned):
    // it ends 3.8° off towards the little finger and strays 14.6° at most;
    // until then it ended 11.6° off towards the thumb.
    // Carpus round 7 (the pisiform turned by its measured coupling and
    // re-seated on the Brown carpal database, which re-sets flexor carpi
    // ulnaris's tendon; re-pinned): it ends 2.1° off and strays 13.8°; until
    // then 3.8° and 14.6°.
    // Hand round H2k (the thumb ray seated on the trapezium, which moves the
    // four long thumb tendons, two of them wrist deviators; re-pinned): it
    // ends 1.23° off and strays 12.35°; until then 2.1° and 13.8°.
    // Hand round H2p (H1's lumped interossei on H2's rule, so FDS and FDP,
    // which cross the wrist, carry less of the grasp; re-pinned): it ends
    // 0.48° off and strays 11.72°; until then 1.23° and 12.35°. The window's
    // floor stays above the 0.11° the stretched reckoning reaches.
    // Hand round H2r (the long finger flexors' measured wrist levers and
    // operating lengths, and H1's PIP and DIP excursion; re-pinned): it ends
    // 0.24° off and strays 10.67°; until then 0.48° and 11.72°.
    // Hand round H2s (the lumped interossei on their measured 2.57 mm lever,
    // so FDS and FDP, which cross the wrist and deviate it, carry more of the
    // grasp; re-pinned): it ends 5.41° off and strays 22.16°, near the end
    // of the wrist's range towards the thumb (24°); until then 0.24° and
    // 10.67°. The same change leaves wrist deviation still moving at the
    // end of the three held-kilogram runs above (they fail; hand-h2s.md).
    // Hand round H2t (the fibres reckoned at the speed the target gives
    // their paths, so their own damping acts on the error; re-pinned):
    // wrist deviation strays 5.10° and ends 0.17° off, and the reckoning's
    // error now shows most at the end in wrist flexion, 1.96° off (the
    // largest of any joint); until then wrist deviation ended 5.41° off and
    // strayed 22.16°. The window is now on wrist deviation's stray and
    // wrist flexion's end.
    // Own-mesh stage 4b (the measured elbow attachments: ECRB, ECU and ED,
    // which cross the wrist, arise from `bernholt2020`'s footprints;
    // re-pinned in quotes lane Q2, 2026-11-30): wrist flexion ends 0.96°
    // off and wrist deviation strays 5.32°; until then 1.96° and 5.10°. The
    // window on the end becomes 0.46–1.46°; its floor stays above the 0.03°
    // the stretched reckoning reaches.
    // Own-mesh stage 11 (the biceps's and the long triceps's measured
    // scapular origins, `arm_origins`; re-pinned, 2026-12-02): wrist flexion
    // ends 0.36° off and wrist deviation strays 3.27°; until then 0.83° and
    // 5.41°. The window on the end narrows to 0.11–0.61° so that its floor
    // stays well above the 0.03° the stretched reckoning reaches; the
    // window on the stray keeps its width (2.77–3.77°).
    // Issue I54 (the biceps's long head over the humeral head, both heads'
    // tendons set with the shoulder blade turning, so that their fibres are
    // longer; 2026-12-23): the reckoning runs away again, at once. Within
    // 0.1 s the forearm turns 20.9° off its target and the shoulder 14.3°,
    // where the stretched reckoning keeps every joint within 0.14° over the
    // whole run; it does not reach its end (until then wrist flexion ended
    // 0.36° off and wrist deviation strayed 3.27°). So the test reads the
    // first 0.1 s: a demonstration on the model, not a measurement. Its
    // bound asks only that the error be far larger than the right
    // reckoning's.
    let run = whole_arm_with(Tendon::Stretchy, false, Girdle::Fixed, 0.1)?;
    let forearm = run.strayed[4].to_degrees().abs();
    println!("after 0.1 s the forearm has strayed {forearm:.1}° from its target");
    assert!(forearm > 10.0, "strayed {forearm:.2}°");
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
    let unaccounted = run.gained - (run.work - run.lost - run.elements_lost);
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

// The moving shoulder girdle (shoulder round 1, issue I21;
// `reports/shoulder-round1-girdle.md`). The arm assembled with
// `Girdle::Rhythm`: the clavicle and scapula re-posed to the measured
// resting posture and turned with the humerus's elevation by r14m's
// composite rhythm, the humeral head carried by the scapula.

fn girdle_arm() -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::atlas_with(Tendon::Rigid, Girdle::Rhythm)?)
}

/// The thorax's ISB axes as columns, made exactly orthonormal as the
/// rhythm makes them.
fn thorax_axes(girdle: &GirdleDefinition) -> Matrix3<f64> {
    let column = |k: usize| Vector3::from(girdle.thorax_axes[k]);
    let x = column(0).normalize();
    let z = x.cross(&column(1)).normalize();
    Matrix3::from_columns(&[x, z.cross(&x), z])
}

/// The measured names of the girdle's posture in pose `q` (degrees):
/// scapular protraction, upward rotation and posterior tilt, clavicle
/// retraction and elevation.
fn girdle_posture(arm: &Arm, q: &DVector<f64>) -> Result<[f64; 5], Box<dyn Error>> {
    let girdle = arm.definition.girdle.as_ref().ok_or("no girdle")?;
    let t = thorax_axes(girdle);
    let kinematics = arm.model.skeleton().kinematics(q)?;
    let angles = |name: &str, atlas: &[f64; 3]| -> Result<[f64; 3], Box<dyn Error>> {
        let body = arm.body(name).ok_or("no girdle bone")?;
        let turned = kinematics.rotation(body.link)?;
        Ok(isb_angles(&(t.transpose() * turned * t * isb_rotation(atlas))).map(f64::to_degrees))
    };
    let s = angles("scapula", &girdle.scapula.atlas_angles)?;
    let c = angles("clavicle", &girdle.clavicle.atlas_angles)?;
    Ok([s[0], -s[1], s[2], -c[0], -c[1]])
}

/// The measured resting posture the girdle is fitted to (degrees, mean and
/// pooled SD; `models/arm/spec.toml`, `[girdle.rest]`), every study's
/// scapula in the ISB frame on the acromial angle as the model's is
/// (shoulder round 2): matsumura2020 standing (upright CT, n 100) and the
/// kolz2021data static trials re-expressed in that frame (n 20); the
/// clavicle from matsumura2020 and ludewig2009 (n 11), weighted by number.
const REST_COMPOSITE: [(&str, f64, f64); 5] = [
    ("scapular protraction", 28.7, 7.0),
    ("scapular upward rotation", 9.9, 5.4),
    ("scapular posterior tilt", -8.3, 5.7),
    ("clavicle retraction", 22.6, 5.2),
    ("clavicle elevation", 6.9, 3.9),
];

#[test]
fn the_girdle_rests_on_the_ribs_near_the_measured_posture() -> TestResult {
    let arm = girdle_arm()?;
    let girdle = arm.definition.girdle.as_ref().ok_or("no girdle")?;
    let rest = arm.reference_pose();
    let found = girdle_posture(&arm, &rest)?;
    // The skeleton puts the bones where the definition says.
    let wanted = [
        girdle.scapula.rest_angles[0].to_degrees(),
        -girdle.scapula.rest_angles[1].to_degrees(),
        girdle.scapula.rest_angles[2].to_degrees(),
        -girdle.clavicle.rest_angles[0].to_degrees(),
        -girdle.clavicle.rest_angles[1].to_degrees(),
    ];
    println!("angle: model at rest | measured composite (SD) | z");
    for (k, (name, mean, sd)) in REST_COMPOSITE.iter().enumerate() {
        assert!(
            (found[k] - wanted[k]).abs() < 1e-6,
            "{name}: {} against {}",
            found[k],
            wanted[k]
        );
        let z = (found[k] - mean) / sd;
        println!("{name}: {:.1} | {mean} ({sd}) | {z:+.2}", found[k]);
        // The fit keeps the scapula on the ribs at the cost of clavicle
        // retraction (-1.44 SD) and protraction and tilt (-0.8 SD); every
        // angle stays within one and a half standard deviations.
        assert!(z.abs() < 1.5, "{name}: {z:+.2} SD");
    }
    // The fixed girdle's posture, for the record: protraction 15.5° (-2.4
    // SD), upward rotation 17.1° (+2.4 SD), clavicle elevation 16.6° (+3.2
    // SD) (R18c section 1.2).
    Ok(())
}

#[test]
fn the_girdle_follows_the_composite_rhythm() -> TestResult {
    let arm = girdle_arm()?;
    let upward = |abduction: f64| -> Result<f64, Box<dyn Error>> {
        Ok(girdle_posture(&arm, &pose(&arm, &[("shoulder_abduction", abduction)])?)?[1])
    };
    println!("abduction: scapular upward rotation, protraction, tilt; clavicle retraction, elevation (degrees)");
    for abduction in [0.0, 30.0, 60.0, 90.0, 120.0, 150.0] {
        let p = girdle_posture(&arm, &pose(&arm, &[("shoulder_abduction", abduction)])?)?;
        println!(
            "{abduction}: {:.1}, {:.1}, {:.1}; {:.1}, {:.1}",
            p[1], p[0], p[2], p[3], p[4]
        );
    }
    // r14m section 3.3: 0.32 per degree (0.28 to 0.40).
    let slope = (upward(120.0)? - upward(60.0)?) / 60.0;
    assert!((slope - 0.32).abs() < 1e-9, "{slope}");
    // kolz2021 Table 1: glenohumeral elevation 102° (SD 8) at 157° of
    // humerothoracic elevation in the scapular plane. In the model, the
    // humerus's long axis against the scapula's (ISB −Y), less that angle
    // at rest, plus the measured rest value (ludewig2009, 0.8°).
    let glenohumeral = |abduction: f64| -> Result<f64, Box<dyn Error>> {
        let q = pose(&arm, &[("shoulder_abduction", abduction)])?;
        let kinematics = arm.model.skeleton().kinematics(&q)?;
        let mark = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
            let found = arm
                .definition
                .landmarks
                .iter()
                .find(|m| m.name == name)
                .ok_or("no landmark")?;
            let body = arm.body(&found.body).ok_or("no body")?;
            Ok(arm.carried(body, &Vector3::from(found.at), &kinematics)?)
        };
        let humerus = (mark("elbow_centre")? - mark("shoulder_centre")?).normalize();
        let girdle = arm.definition.girdle.as_ref().ok_or("no girdle")?;
        let t = thorax_axes(girdle);
        let scapula = kinematics.rotation(arm.body("scapula").ok_or("no scapula")?.link)?
            * t
            * isb_rotation(&girdle.scapula.atlas_angles);
        Ok((-scapula.column(1).into_owned())
            .angle(&humerus)
            .to_degrees())
    };
    let at_rest = glenohumeral(0.0)?;
    let high = glenohumeral(157.0)? - at_rest + 0.8;
    println!("glenohumeral elevation at 157° of abduction: {high:.1}° (102, SD 8, measured)");
    assert!((high - 102.0).abs() < 2.0 * 8.0, "{high}");
    Ok(())
}

/// The atlas surface `file`, in the model's world frame (metres).
fn atlas_surface(file: &str) -> Result<TriangleMesh, Box<dyn Error>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/atlas/bodyparts3d/original/release4.0_isa_obj99")
        .join(format!("{file}.obj"));
    let to_world = Matrix3::new(0.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0) * 1e-3;
    Ok(parse_obj(&std::fs::read_to_string(path)?)?.transformed(&to_world, &Vector3::zeros())?)
}

/// The least distance from the humerus to the underside of the acromion
/// (R18c's rule: scapula triangles facing down that lie wholly above the
/// head's top less 8 mm), in pose `q`, bone to bone, in metres.
struct Subacromial {
    acromion: Bvh,
    humerus: Vec<Vector3<f64>>,
}

impl Subacromial {
    fn new(arm: &Arm) -> Result<Self, Box<dyn Error>> {
        let scapula = atlas_surface("FJ3384")?;
        let humerus = atlas_surface("FJ3368")?;
        let head = Vector3::from(arm.body("humerus").ok_or("no humerus")?.reference_origin);
        let radius = 0.0229272454;
        let mut triangles = Vec::new();
        for (index, triangle) in scapula.triangles().iter().enumerate() {
            let [a, b, c] = scapula.triangle(index);
            let normal = (b - a).cross(&(c - a)).normalize();
            if normal.y < -0.5 && a.y.min(b.y).min(c.y) > head.y + radius - 0.008 {
                triangles.push(*triangle);
            }
        }
        let underside = TriangleMesh::new(scapula.vertices().to_vec(), triangles)?;
        Ok(Self {
            acromion: Bvh::build(&underside).map_err(|e| format!("{e:?}"))?,
            humerus: humerus
                .vertices()
                .iter()
                .copied()
                .filter(|v| (v - head).norm() < 0.045)
                .collect(),
        })
    }

    fn distance(&self, arm: &Arm, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
        let kinematics = arm.model.skeleton().kinematics(q)?;
        let humerus = arm.body("humerus").ok_or("no humerus")?;
        // The acromion moves with the scapula, or with the thorax when the
        // girdle is fixed.
        let (link, origin) = match arm.body("scapula") {
            Some(scapula) => (scapula.link, scapula.reference_origin),
            None => {
                let thorax = arm.body("thorax").ok_or("no thorax")?;
                (thorax.link, thorax.reference_origin)
            }
        };
        let (turn, at) = (kinematics.rotation(link)?, kinematics.origin(link)?);
        let mut least = f64::INFINITY;
        for v in &self.humerus {
            let world = arm.carried(humerus, v, &kinematics)?;
            let in_atlas = origin + turn.transpose() * (world - at);
            least = least.min(self.acromion.closest_point(&in_atlas).distance);
        }
        Ok(least)
    }
}

#[test]
fn subacromial_space_with_the_moving_girdle() -> TestResult {
    // graichen1999 (abstract; 12 volunteers, open MRI): the least 3-D
    // acromiohumeral distance 7.0 mm (SD 1.6) at 30° of abduction and 3.9 mm
    // (SD 1.8) at 120°; petersson1984 (abstract; 175 shoulders, radiographs):
    // 9 to 10 mm with the arm at the side.
    let (fixed, moving) = (Arm::atlas_as_drawn(Tendon::Rigid)?, girdle_arm()?);
    let space = Subacromial::new(&moving)?;
    println!("abduction: least acromiohumeral distance, fixed girdle | moving girdle (mm)");
    let mut found = Vec::new();
    for abduction in [0.0, 30.0, 60.0, 90.0, 120.0] {
        let (a, b) = (
            space.distance(&fixed, &pose(&fixed, &[("shoulder_abduction", abduction)])?)?,
            space.distance(
                &moving,
                &pose(&moving, &[("shoulder_abduction", abduction)])?,
            )?,
        );
        println!("{abduction}: {:.1} | {:.1}", a * 1e3, b * 1e3);
        found.push(b);
    }
    let rest = space.distance(&moving, &moving.reference_pose())?;
    println!("moving girdle at rest: {:.1} mm", rest * 1e3);
    // Within one SD of graichen1999 at 30 degrees and two at 120 (the model
    // has no superior translation of the head, which closes the space in
    // vivo; giphart2012, abstract: 2.6 mm at 83 degrees of scaption).
    assert!(
        (found[1] - 0.0070).abs() < 0.0016,
        "{:.1} mm at 30",
        found[1] * 1e3
    );
    assert!(
        (found[4] - 0.0039).abs() < 2.0 * 0.0018,
        "{:.1} mm at 120",
        found[4] * 1e3
    );
    Ok(())
}

/// A printed diagnostic since own-mesh stage 11 (2026-12-02), not a check.
///
/// As `shoulder_moment_arms_compared_with_ackland_2008`, with the girdle
/// moving: Ackland's rig turned the scapula 1 degree for every 2 of the
/// humerus beyond 30 degrees, as the composite rhythm does (2.1). It is
/// not like for like with Ackland's measurement (own-mesh stage 10,
/// section 1, from the paper read in full): Ackland's angles and levers are
/// glenohumeral, "the gradient of the plot of tendon excursion vs. joint
/// angle" against the humerus turned on the scapula, with the scapulohumeral
/// parts' pulleys riding on the scapula so that their lines "remained fixed
/// relative to the scapula"; this reading takes the lever about the
/// model's shoulder coordinate, which with the girdle moving turns the
/// humerus against the trunk, at a humerus-to-trunk angle equal to
/// Ackland's glenohumeral one. By the owner's rule a target comparing
/// unlike conditions is replaced by a like-for-like one: the per-comparison
/// tests of `ackland_parts.rs` (fixed girdle, against Ackland's SDs) and
/// the fixed-girdle aggregate above. The lists it pinned until stage 11
/// (`GIRDLE_WRONG_WAY`, `GIRDLE_FAR`) are printed beside the model's for
/// the record; nothing is asserted. Register finding
/// `ackland-moving-girdle-comparison-not-like-for-like`.
#[test]
#[ignore = "diagnostic, not like for like (own-mesh stage 11): reads the lever about the humerus-to-trunk coordinate with the girdle moving, where Ackland's levers are glenohumeral with the lines fixed to the scapula (fixed girdle); the like-for-like checks are ackland_parts.rs and the fixed-girdle aggregate. Run with --ignored --nocapture"]
fn girdle_moment_arms_compared_with_ackland_2008() -> TestResult {
    let (wrong_way, far) = ackland_comparison(&girdle_arm()?)?;
    println!("the other sign, as pinned until own-mesh stage 11: {GIRDLE_WRONG_WAY:?}");
    println!("more than 20 mm off, as pinned until own-mesh stage 11: {GIRDLE_FAR:?}");
    println!(
        "the other sign: {} now, {} pinned; more than 20 mm off: {} now, {} pinned",
        wrong_way.len(),
        GIRDLE_WRONG_WAY.len(),
        far.len(),
        GIRDLE_FAR.len()
    );
    Ok(())
}

#[test]
fn girdle_shoulder_strength_compared_with_holzbaur_2007() -> TestResult {
    // Shoulder round 6, item 3: like for like with the held-arm protocol,
    // the moment about the glenohumeral joint at the rhythm's posture. The
    // comparison about the shoulder coordinate, which credits the shoulder
    // blade's own muscles with the arm's elevation through the rhythm, is
    // printed for the record.
    let (geared_abduction, geared_adduction) = holzbaur_ratios(Girdle::Rhythm)?;
    println!(
        "about the shoulder coordinate (the rhythm's credit included): abduction {geared_abduction:.2}, adduction {geared_adduction:.2}"
    );
    let (abduction, adduction) = holzbaur_ratios_about(Girdle::Rhythm, Leverage::Glenohumeral)?;
    assert!(
        (GIRDLE_ABDUCTION_BAND.0..=GIRDLE_ABDUCTION_BAND.1).contains(&abduction),
        "abduction {abduction:.2}"
    );
    assert!(
        (GIRDLE_ADDUCTION_BAND.0..=GIRDLE_ADDUCTION_BAND.1).contains(&adduction),
        "adduction {adduction:.2}"
    );
    Ok(())
}

#[test]
fn muscle_lines_under_the_coracoacromial_arch() -> TestResult {
    // How deep the lines that pass under the acromion and the coracoid go
    // into the scapula's bone above the head of the humerus, over flexion
    // and abduction (0 to 150°, rotation 0), with the girdle moving. Path
    // points are sampled every 2 mm.
    let arm = girdle_arm()?;
    let scapula = atlas_surface("FJ3384")?;
    let inside = WindingTree::new(&scapula).map_err(|e| format!("{e:?}"))?;
    let surface = Bvh::build(&scapula).map_err(|e| format!("{e:?}"))?;
    let body = arm.body("scapula").ok_or("no scapula")?;
    let head = arm.body("humerus").ok_or("no humerus")?.reference_origin;
    println!("muscle: deepest point inside the acromion or coracoid (mm), and where");
    let mut deepest_of = Vec::new();
    for muscle in [
        "supraspinatus",
        "deltoid_acromial",
        "deltoid_clavicular",
        "deltoid_spinal",
        "biceps_long",
        "biceps_short",
        "infraspinatus_superior",
        "infraspinatus_inferior",
        "subscapularis_superior",
        "subscapularis_middle",
        "subscapularis_inferior",
        "coracobrachialis",
    ] {
        let index = arm.muscle(muscle).ok_or("no muscle")?;
        // Deepest in one plane at a time (flexion or abduction alone, as
        // measured arms move), and over the grid of both together.
        let (mut plane, mut grid, mut at) = (0.0_f64, 0.0_f64, (0.0, 0.0));
        let mut where_plane = Vector3::zeros();
        for flexion in (0..=5).map(|k| f64::from(k) * 30.0) {
            for abduction in (0..=5).map(|k| f64::from(k) * 30.0) {
                let q = pose(
                    &arm,
                    &[
                        ("shoulder_flexion", flexion),
                        ("shoulder_abduction", abduction),
                    ],
                )?;
                let kinematics = arm.model.skeleton().kinematics(&q)?;
                let (turn, origin) = (
                    kinematics.rotation(body.link)?,
                    kinematics.origin(body.link)?,
                );
                let state = arm.model.muscles()[index].path.state_in(
                    arm.model.skeleton(),
                    &q,
                    &kinematics,
                )?;
                for pair in state.points.windows(2) {
                    let steps = ((pair[1] - pair[0]).norm() / 0.002).ceil().max(1.0) as usize;
                    for step in 0..=steps {
                        let world = pair[0] + (pair[1] - pair[0]) * (step as f64 / steps as f64);
                        let p = body.reference_origin + turn.transpose() * (world - origin);
                        // Over the head and lateral of the glenoid's neck:
                        // the acromion, the coracoid and the arch between
                        // them (the neck and the root of the spine, medial
                        // of this, are issue I22's).
                        let arch = p.y > head.y + 0.01 && p.z > head.z - 0.02;
                        if arch && inside.inside(&p) {
                            let depth = surface.closest_point(&p).distance;
                            if depth > grid {
                                (grid, at) = (depth, (flexion, abduction));
                            }
                            if (flexion == 0.0 || abduction == 0.0) && depth > plane {
                                plane = depth;
                                where_plane = (p - head) * 1e3;
                            }
                        }
                    }
                }
            }
        }
        println!(
            "{muscle}: {:.1} in one plane (at {:.0}, {:.0}, {:.0} mm from the head centre, atlas axes); {:.1} over both, at flexion {}°, abduction {}°",
            plane * 1e3,
            where_plane.x,
            where_plane.y,
            where_plane.z,
            grid * 1e3,
            at.0,
            at.1
        );
        deepest_of.push((muscle, plane));
    }
    // The lines that pass under the arch stay out of it in one plane. The
    // middle deltoid's origin is placed inside the acromion (I22's
    // attachments inside their bone) and is reported only.
    for (muscle, depth) in deepest_of {
        if [
            "supraspinatus",
            "infraspinatus_superior",
            "infraspinatus_inferior",
            "biceps_long",
        ]
        .contains(&muscle)
        {
            assert!(depth < 0.001, "{muscle}: {:.1} mm", depth * 1e3);
        }
    }
    Ok(())
}

/// The cuff lines wrapped on the humerus's joined head and neck.
const HEAD_AND_NECK_LINES: [&str; 4] = [
    "subscapularis_superior",
    "subscapularis_middle",
    "subscapularis_inferior",
    "infraspinatus_inferior",
];

/// How far a point lies inside a joined head-and-neck surface (positive
/// inside; metres).
fn into_head_and_neck(obstacle: &biomech::wrap::Obstacle, x: &Vector3<f64>) -> f64 {
    let biomech::wrap::Obstacle::HeadAndNeck {
        center,
        axis,
        radius,
        neck_radius,
    } = *obstacle
    else {
        return f64::NEG_INFINITY;
    };
    let r = neck_radius.min(radius);
    let crease = (radius * radius - r * r).max(0.0).sqrt();
    let rel = x - center;
    let h = rel.dot(&axis);
    let into_sphere = radius - rel.norm();
    let into_neck = if h >= crease {
        r - (rel - axis * h).norm()
    } else {
        f64::NEG_INFINITY
    };
    into_sphere.max(into_neck)
}

#[test]
fn the_head_and_neck_lines_keep_outside_the_head_and_neck_over_the_ranges() -> TestResult {
    // Shoulder round 7. Over flexion −60…180°, abduction 0…180° and
    // rotation −90…30° (every 30°), with the girdle fixed and moving, the
    // lines wrapped on the joined head and neck keep outside that surface:
    // no pose falls back to the head's sphere path, which in round 6 went
    // up to 11.9 mm into the humerus (subscapularis middle, rotation −90°,
    // abduction 30°). The deepest point in the atlas humerus is reported:
    // what remains is where the bone stands beyond the head's sphere (the
    // lesser tubercle).
    let humerus_mesh = atlas_surface("FJ3368")?;
    let inside = WindingTree::new(&humerus_mesh).map_err(|e| format!("{e:?}"))?;
    let surface = Bvh::build(&humerus_mesh).map_err(|e| format!("{e:?}"))?;
    for (label, arm) in [
        ("fixed", Arm::atlas_as_drawn(Tendon::Rigid)?),
        ("moving", girdle_arm()?),
    ] {
        let humerus = arm.body("humerus").ok_or("no humerus")?;
        for muscle in HEAD_AND_NECK_LINES {
            let index = arm.muscle(muscle).ok_or("no muscle")?;
            let path = &arm.model.muscles()[index].path;
            let (mut worst, mut bone) = (f64::NEG_INFINITY, (0.0_f64, [0.0; 3]));
            for flexion in (0..=8).map(|k| -60.0 + 30.0 * f64::from(k)) {
                for abduction in (0..=6).map(|k| 30.0 * f64::from(k)) {
                    for rotation in (0..=4).map(|k| -90.0 + 30.0 * f64::from(k)) {
                        let q = pose(
                            &arm,
                            &[
                                ("shoulder_flexion", flexion),
                                ("shoulder_abduction", abduction),
                                ("shoulder_rotation", rotation),
                            ],
                        )?;
                        let kinematics = arm.model.skeleton().kinematics(&q)?;
                        let state = path.state_in(arm.model.skeleton(), &q, &kinematics)?;
                        let obstacles: Vec<_> = path
                            .wraps()
                            .iter()
                            .map(|wrap| {
                                let turn = kinematics.rotation(wrap.link)?;
                                Ok(match wrap.obstacle {
                                    biomech::wrap::Obstacle::HeadAndNeck {
                                        center,
                                        axis,
                                        radius,
                                        neck_radius,
                                    } => Some(biomech::wrap::Obstacle::HeadAndNeck {
                                        center: kinematics.point(wrap.link, &center)?,
                                        axis: turn * axis,
                                        radius,
                                        neck_radius,
                                    }),
                                    _ => None,
                                })
                            })
                            .collect::<Result<Vec<_>, Box<dyn Error>>>()?
                            .into_iter()
                            .flatten()
                            .collect();
                        assert!(!obstacles.is_empty(), "{muscle} has no head-and-neck wrap");
                        let (turn, at) = (
                            kinematics.rotation(humerus.link)?,
                            kinematics.origin(humerus.link)?,
                        );
                        for pair in state.points.windows(2) {
                            let steps =
                                ((pair[1] - pair[0]).norm() / 0.001).ceil().max(1.0) as usize;
                            for step in 0..=steps {
                                let x =
                                    pair[0] + (pair[1] - pair[0]) * (step as f64 / steps as f64);
                                for obstacle in &obstacles {
                                    worst = worst.max(into_head_and_neck(obstacle, &x));
                                }
                                let p = humerus.reference_origin + turn.transpose() * (x - at);
                                if inside.inside(&p) {
                                    let depth = surface.closest_point(&p).distance;
                                    if depth > bone.0 {
                                        bone = (depth, [flexion, abduction, rotation]);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            println!(
                "{label} girdle, {muscle}: deepest inside the head and neck {:.3} mm; in the humerus {:.1} mm (flexion {}°, abduction {}°, rotation {}°)",
                worst.max(0.0) * 1e3,
                bone.0 * 1e3,
                bone.1[0],
                bone.1[1],
                bone.1[2]
            );
            // The drawn arcs' chords cut in by up to 59 µm (R (1 − cos
            // 0.075) for a 21 mm head); a fallback path goes millimetres in.
            assert!(worst < 1e-4, "{label}, {muscle}: {:.3} mm", worst * 1e3);
        }
    }
    Ok(())
}

/// Each capsule line's name and tension (N).
type Tensions = Vec<(String, f64)>;

/// The capsule lines' passive torque about `coordinate` in pose `q`, with
/// each line's tension: positive turns the coordinate up.
fn capsule_torque(
    arm: &Arm,
    coordinate: &str,
    q: &DVector<f64>,
) -> Result<(f64, Tensions), Box<dyn Error>> {
    let girdle = arm.definition.girdle.as_ref().ok_or("no girdle")?;
    let index = arm.coordinate(coordinate).ok_or("no coordinate")?;
    let (mut torque, mut tensions) = (0.0, Vec::new());
    for line in capsule_lines(girdle, &arm.bodies)? {
        let state = line.path.state(arm.model.skeleton(), q)?;
        let (tension, _) = line.tension(state.length);
        torque += tension * state.moment_arms[index];
        tensions.push((line.name.clone(), tension));
    }
    Ok((torque, tensions))
}

#[test]
fn the_capsule_restrains_only_the_ends_of_the_range() -> TestResult {
    let arm = girdle_arm()?;
    // Silent in mid-range (R18c: in situ force 0 there; debski1999,
    // sekiya2012): at rest no line pulls.
    let (_, at_rest) = capsule_torque(&arm, "shoulder_rotation", &arm.reference_pose())?;
    println!("tension at rest: {at_rest:?}");
    assert!(at_rest.iter().all(|(_, t)| *t == 0.0), "{at_rest:?}");
    // And in the whole-arm task's target posture, mid-range.
    let target = pose(
        &arm,
        &[
            ("shoulder_flexion", 50.0),
            ("shoulder_abduction", 20.0),
            ("shoulder_rotation", 20.0),
            ("elbow_flexion", 80.0),
        ],
    )?;
    let (_, in_target) = capsule_torque(&arm, "shoulder_rotation", &target)?;
    println!("tension in the whole-arm target posture: {in_target:?}");
    assert!(in_target.iter().all(|(_, t)| *t == 0.0), "{in_target:?}");
    // External rotation at 60 degrees of glenohumeral abduction: with the
    // capsule and the coracohumeral ligament alone, 3 N m turned the joint to
    // 52 and 57.3 degrees of external rotation against the scapula in two
    // male shoulders (moore2010, drury2011); the same rig's strain-free
    // reference is 10 degrees, and under an anterior load the anterior band
    // strains from 10 degrees on (drury2011). On the moving girdle that
    // abduction is the model's 94.1 degrees, and the scapula's 10 and 54.7
    // degrees are the model's rotation of +30.2 and -14.5 degrees (found by
    // the builder; the atlas arm hangs 38 degrees externally rotated against
    // the glenoid's normal). Shoulder round 2 found 96.9, +30.3 and -12.5;
    // round 3 gave the scapula its steeper posterior tilt. The tissue-law
    // lines' cross-sections are scaled (12.10 times since defaults round D1
    // put the capsule's humeral ends on the head frame; 5.02 from shoulder
    // round 3, 5.34 in round 2; a calibration kept by the owner's decision of
    // 2026-11-19 until a capsule membrane replaces it) so that the lines hold
    // 3 N m at 54.7 degrees.
    println!("model rotation at 94.1 deg abduction: capsule torque against external rotation (N m), tensions (N)");
    for rotation in (0..=12).map(|k| 40.0 - f64::from(k) * 7.5) {
        let q = pose(
            &arm,
            &[
                ("shoulder_abduction", 94.1),
                ("shoulder_rotation", rotation),
            ],
        )?;
        let (torque, tensions) = capsule_torque(&arm, "shoulder_rotation", &q)?;
        let pulling: Vec<String> = tensions
            .iter()
            .filter(|(_, t)| *t > 0.0)
            .map(|(n, t)| format!("{n} {t:.0}"))
            .collect();
        println!("{rotation}: {torque:.2}; {}", pulling.join(", "));
    }
    let at = |rotation: f64| -> Result<f64, Box<dyn Error>> {
        let q = pose(
            &arm,
            &[
                ("shoulder_abduction", 94.1),
                ("shoulder_rotation", rotation),
            ],
        )?;
        Ok(capsule_torque(&arm, "shoulder_rotation", &q)?.0)
    };
    // Silent up to the strain-free reference, 3 N m at the measured angle.
    assert!(at(30.2)?.abs() < 0.05, "{}", at(30.2)?);
    let fitted = at(-14.5)?;
    assert!((2.7..3.3).contains(&fitted), "{fitted}");
    // Internal rotation at 90 degrees of abduction (the posterior band,
    // nourissat2024's 64 degrees).
    println!("internal rotation at 90 deg abduction: capsule torque (N m)");
    for internal in (0..=12).map(|k| f64::from(k) * 5.0) {
        let q = pose(
            &arm,
            &[
                ("shoulder_abduction", 90.0),
                ("shoulder_rotation", internal),
            ],
        )?;
        let (torque, _) = capsule_torque(&arm, "shoulder_rotation", &q)?;
        println!("{internal}: {torque:.2}");
    }
    Ok(())
}

#[test]
fn shoulder_fibre_lengths_with_the_moving_girdle() -> TestResult {
    // The same grid and bounds as `shoulder_fibre_lengths_over_the_ranges_of_motion`.
    let arm = girdle_arm()?;
    println!("muscle: shortest to longest fibre length over optimal (moving girdle)");
    let mut outside = Vec::new();
    for muscle in SHOULDER {
        let (mut shortest, mut longest) = (f64::INFINITY, f64::NEG_INFINITY);
        let mut at_shortest = [0.0; 3];
        for flexion in 0..6 {
            for abduction in 0..6 {
                for rotation in 0..6 {
                    let mut q = DVector::zeros(arm.coordinates.len());
                    let mut angles = [0.0; 3];
                    for (k, (name, step)) in [
                        ("shoulder_flexion", flexion),
                        ("shoulder_abduction", abduction),
                        ("shoulder_rotation", rotation),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let index = arm.coordinate(name).ok_or("no coordinate")?;
                        let [low, high] = arm.coordinates[index].range;
                        q[index] = low + (high - low) * f64::from(step) / 5.0;
                        angles[k] = q[index].to_degrees();
                    }
                    let length = norm_fibre_length(&arm, muscle, &q)?;
                    if length < shortest {
                        at_shortest = angles;
                    }
                    shortest = shortest.min(length);
                    longest = longest.max(length);
                }
            }
        }
        println!(
            "{muscle}: {shortest:.2} to {longest:.2} (shortest at flexion {:.0}°, abduction {:.0}°, rotation {:.0}°)",
            at_shortest[0], at_shortest[1], at_shortest[2]
        );
        if !(shortest > 0.4 && longest < 1.7) {
            outside.push(muscle);
        }
    }
    // Shoulder round 3's split left the middle subscapularis at 0.37 at one
    // corner of the grid (66 degrees of extension, 180 of abduction, 62 of
    // external rotation). Since shoulder round 4 inserts it on the measured
    // footprint (vanbeesel2025, scaled to gabardo2024) it runs 0.58 to
    // 1.33, and no muscle is outside.
    assert!(outside.is_empty(), "{outside:?}");
    Ok(())
}

/// Printed only since own-mesh stage 11 (`girdle_moment_arms_compared_with_
/// ackland_2008` is an ignored diagnostic, not like for like); the list as
/// it was last pinned, kept as the record.
///
/// With the girdle moving, the comparisons with the other sign: four of
/// thirty-four. The upper infraspinatus at 28 degrees of abduction is
/// right since shoulder round 3 split it (8.0 mm against 13.4). The others
/// are all parts of the cuff measured where the arm is raised to 75 to 94
/// degrees or at the start of flexion: the lower infraspinatus abducts at
/// 75 degrees in the specimens (10.9 mm) and adducts slightly in the model
/// (-3.3); the middle and lower subscapularis adduct at 90 to 94 degrees
/// in the specimens (-12.7 and -16.6 mm) and abduct slightly in the model
/// (5.2 and 2.1); the lower subscapularis extends at the start of flexion
/// (-8.7 against 10.4). Each part's line runs from its band of the origin
/// to its band of the tendon's footprint, which is narrow, so the parts'
/// lines converge on the head (`reports/shoulder-round3.md` section 2).
///
/// Shoulder round 4: three of thirty-four. With subscapularis inserting
/// across van Beesel's footprint scaled to gabardo2024's mean
/// (`reports/shoulder-round4.md` section 2), its middle and lower parts
/// adduct at 90 to 94 degrees as measured (-3.8 and -9.4 mm against -12.7
/// and -16.6), but the middle part now extends at the start of flexion
/// (-4.8 against 24.2; it flexed 5.4 before), as the lower part still does
/// (-12.7 against 10.4). The lower infraspinatus is unchanged (-4.6 against
/// 10.9).
const GIRDLE_WRONG_WAY: [&str; 3] = [
    "infraspinatus inferior coronal-plane abduction",
    "subscapularis middle flexion",
    "subscapularis inferior flexion",
];
/// With the girdle moving, the eleven more than 20 mm away: the fixed
/// girdle's list less the middle and lower subscapularis in flexion, with
/// the front of the deltoid in flexion (7.8 mm against 40 at 120 degrees),
/// the middle deltoid in abduction (7.4 against 29.1 at 86 degrees; the
/// scapula's steeper posterior tilt since round 3) and teres major in
/// flexion (32 against 54 at 56 degrees). Shoulder round 4 adds the middle
/// and lower subscapularis in flexion, now of the wrong sign (above).
const GIRDLE_FAR: [&str; 13] = [
    "deltoid anterior flexion",
    "deltoid middle coronal-plane abduction",
    "supraspinatus anterior flexion",
    "supraspinatus posterior flexion",
    "subscapularis superior flexion",
    "subscapularis middle flexion",
    "subscapularis inferior flexion",
    "teres major  flexion",
    "pectoralis major superior coronal-plane abduction",
    "pectoralis major superior flexion",
    "pectoralis major inferior flexion",
    "latissimus dorsi middle flexion",
    "latissimus dorsi inferior flexion",
];
/// With the girdle moving and its own muscles in the arm, the model holds
/// 0.84 of the men's abduction moment at 60 degrees (0.54 before shoulder
/// round 3 gave the shoulder's muscles their measured shares and the
/// scapula its steeper tilt). Against Hughes et al. 1999's young men
/// abduction at 60 degrees is 1.39 of theirs; Holzbaur's five men were
/// stronger in abduction than every other sample read.
///
/// Shoulder round 6: the comparison is about the glenohumeral joint (item
/// 3), as the held-arm protocol measures; about the shoulder coordinate the
/// rhythm credited the trapezius and the lower serratus with about 21 N·m
/// of abduction. Like for like the model holds 0.52 of Holzbaur's men, so
/// the window on the model's value is 0.45-0.6 (it was 0.7-0.95 about the
/// coordinate, where it now holds 0.67). Against Hughes's young men it holds
/// 0.85, and the two studies pooled by subjects 0.74
/// (`shoulder_strength_against_every_study_pooled_by_subjects`).
const GIRDLE_ABDUCTION_BAND: (f64, f64) = (0.45, 0.6);
/// Adduction 1.03 of the men's (1.43 before shoulder round 3, when the
/// atlas pectoralis major was 4 SD above its measured share).
///
/// Shoulder round 6: 1.05 about the glenohumeral joint (1.09 about the
/// coordinate); the window is kept.
const GIRDLE_ADDUCTION_BAND: (f64, f64) = (0.9, 1.15);

// The girdle's own muscles (shoulder round 2, `reports/shoulder-round2.md`):
// trapezius (three parts), serratus anterior (three), the rhomboids, levator
// scapulae and pectoralis minor, in the arm only with the girdle moving.

const GIRDLE_MUSCLES: [&str; 10] = [
    "trapezius_descending",
    "trapezius_transverse",
    "trapezius_ascending",
    "rhomboid_minor",
    "rhomboid_major",
    "levator_scapulae",
    "serratus_anterior_superior",
    "serratus_anterior_middle",
    "serratus_anterior_inferior",
    "pectoralis_minor",
];

#[test]
fn the_girdle_muscles_turn_the_scapula_as_anatomy_says() -> TestResult {
    // With the rhythm a girdle muscle acts on the arm's elevation through the
    // scapula's upward rotation and the clavicle's elevation. Upward rotators
    // (the upper and lower trapezius, the lower serratus anterior) raise the
    // arm; downward rotators (the rhomboids, levator scapulae, pectoralis
    // minor) lower it (gray1918). Held at 90 degrees of abduction.
    let arm = girdle_arm()?;
    assert!(Arm::atlas_as_drawn(Tendon::Rigid)?
        .muscle("trapezius_ascending")
        .is_none());
    println!("muscle: abduction moment arm at 30 / 90 / 150 deg (mm); flexion at 90 deg");
    let mut found = Vec::new();
    for muscle in GIRDLE_MUSCLES {
        let at = |a: f64| -> Result<f64, Box<dyn Error>> {
            moment_arm(
                &arm,
                muscle,
                "shoulder_abduction",
                &pose(&arm, &[("shoulder_abduction", a)])?,
            )
        };
        let flexion = moment_arm(
            &arm,
            muscle,
            "shoulder_flexion",
            &pose(&arm, &[("shoulder_flexion", 90.0)])?,
        )?;
        let (a30, a90, a150) = (at(30.0)?, at(90.0)?, at(150.0)?);
        println!(
            "{muscle}: {:.1} / {:.1} / {:.1}; {:.1}",
            a30 * 1e3,
            a90 * 1e3,
            a150 * 1e3,
            flexion * 1e3
        );
        found.push((muscle, a90));
    }
    for (muscle, a90) in found {
        let raises = matches!(
            muscle,
            "trapezius_descending" | "trapezius_ascending" | "serratus_anterior_inferior"
        );
        let lowers = matches!(
            muscle,
            "rhomboid_minor" | "rhomboid_major" | "levator_scapulae" | "pectoralis_minor"
        );
        assert!(!raises || a90 > 0.0, "{muscle} {a90}");
        assert!(!lowers || a90 < 0.0, "{muscle} {a90}");
    }
    Ok(())
}

/// The model's largest isometric moments in each direction (N·m): flexion
/// and extension at 30, 60, 90 degrees of flexion, abduction and adduction
/// at 30, 60, 90 degrees of abduction, internal and external rotation at 15
/// degrees of abduction and at 90 with 30 degrees of external rotation; the
/// elbow at 90 degrees, as Hughes et al. 1999 held it.
fn strength_in_every_direction(arm: &Arm) -> Result<Vec<(String, f64)>, Box<dyn Error>> {
    let mut rows = Vec::new();
    for (coordinate, angle) in [
        ("shoulder_flexion", 30.0),
        ("shoulder_flexion", 60.0),
        ("shoulder_flexion", 90.0),
        ("shoulder_abduction", 30.0),
        ("shoulder_abduction", 60.0),
        ("shoulder_abduction", 90.0),
    ] {
        let q = pose(arm, &[(coordinate, angle), ("elbow_flexion", 90.0)])?;
        let (up, down) = strength_as(arm, coordinate, &q, Protocol::Shoulder)?;
        rows.push((format!("{coordinate} + at {angle}"), up));
        rows.push((format!("{coordinate} - at {angle}"), down));
    }
    for (abduction, rotation) in [(15.0, 0.0), (90.0, -30.0)] {
        let q = pose(
            arm,
            &[
                ("shoulder_abduction", abduction),
                ("shoulder_rotation", rotation),
                ("elbow_flexion", 90.0),
            ],
        )?;
        let (internal, external) = strength_as(arm, "shoulder_rotation", &q, Protocol::Shoulder)?;
        rows.push((format!("internal rotation at {abduction}"), internal));
        rows.push((format!("external rotation at {abduction}"), external));
    }
    Ok(rows)
}

/// Hughes et al. 1999 (secondary, through a review's tables; men of 20 to 29
/// years), in the order of [`strength_in_every_direction`] (N·m).
const HUGHES_1999_MEN: [f64; 16] = [
    63.0, 77.0, 50.0, 86.0, 47.0, 87.0, 46.0, 74.0, 40.0, 84.0, 32.0, 79.0, 51.0, 31.0, 48.0, 34.0,
];

/// The model's moments in every direction with the girdle fixed and moving,
/// scaled to Hughes et al. 1999's sample (1.72 m, 76 kg, the whole group's
/// means), and each moving-girdle moment over the men's.
fn hughes_ratios() -> Result<Vec<f64>, Box<dyn Error>> {
    let scaled = |girdle: Girdle| -> Result<Arm, Box<dyn Error>> {
        Ok(Arm::assemble_with(
            serde_json::from_str::<ArmDefinition>(ATLAS_ARM_JSON)?.scaled(1.72, 76.0)?,
            Tendon::Rigid,
            girdle,
        )?)
    };
    let fixed = strength_in_every_direction(&scaled(Girdle::Fixed)?)?;
    let moving = strength_in_every_direction(&scaled(Girdle::Rhythm)?)?;
    println!("direction: fixed girdle | moving girdle with its muscles | men measured (N·m) | moving / measured");
    let mut rows = Vec::new();
    for (k, ((name, f), (_, m))) in fixed.iter().zip(&moving).enumerate() {
        let r = m.abs() / HUGHES_1999_MEN[k];
        println!(
            "{name}: {:.1} | {:.1} | {} | {r:.2}",
            f.abs(),
            m.abs(),
            HUGHES_1999_MEN[k]
        );
        rows.push(r);
    }
    Ok(rows)
}

#[test]
fn shoulder_strength_in_every_direction_against_hughes_1999() -> TestResult {
    let rows = hughes_ratios()?;
    let mean = rows.iter().sum::<f64>() / rows.len() as f64;
    println!("mean ratio {mean:.2}");
    // Found (shoulder round 3): 0.51 (internal rotation at 90 degrees of
    // abduction) to 1.72 (abduction at 90 degrees), 1.14 on average; in
    // shoulder round 2, 0.56 to 1.91 (adduction at 30 degrees, now 1.30),
    // 1.03 on average. Held so that a change is noticed. Re-pinned in the
    // cleanup pass of 2026-11-19 (a window on the model's value, not on the
    // measurement): with the muscle refit round's specific tension (×1.155)
    // the moving girdle gives 0.56 (internal rotation at 90°) to 1.91
    // (abduction at 90°), 1.26 on average, so the window 1.0–1.25 about
    // 1.14 becomes 1.15–1.4 about 1.26. Against the measurement the model
    // is 26 % too strong here on average (reported, not asserted).
    // Re-pinned in shoulder round 4 (a window on the model's value, which
    // moved towards the measurement): serratus anterior with Klein
    // Breteler's measured fibres (296 N for its lower part, 778 N when its
    // fibres were bounded by the atlas path) and subscapularis on its
    // measured footprint give 1.12 on average, so the window 1.15-1.4
    // becomes 1.0-1.25.
    assert!((1.0..1.25).contains(&mean), "{mean}");
    assert!(rows.iter().all(|r| (0.45..2.1).contains(r)), "{rows:?}");
    Ok(())
}

#[test]
fn girdle_muscle_fibre_lengths_over_the_ranges_of_motion() -> TestResult {
    // The same grid and bounds as the shoulder's muscles.
    let arm = girdle_arm()?;
    let mut outside = Vec::new();
    for muscle in GIRDLE_MUSCLES {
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
        if !(shortest > 0.4 && longest < 1.7) {
            outside.push(muscle);
        }
    }
    assert!(outside.is_empty(), "{outside:?}");
    Ok(())
}

// Shoulder round 3 (`reports/shoulder-round3.md`).

#[test]
fn the_front_of_the_deltoid_turns_the_arm_inward_across_rotation() -> TestResult {
    // hik2019's review (secondary, of kuechle2000 and schwartz2013, cadaver
    // shoulders with the arm at the side): the front of the deltoid's
    // internal-rotation moment arm grows with external rotation, to a peak
    // of 16 and 28 mm in the two studies. So it still turns the arm inward
    // at 40 degrees of external rotation. Rotation is positive inward; the
    // elbow at 90 degrees.
    println!("rotation (deg, + inward): front deltoid rotation moment arm, fixed | moving girdle (mm, + inward)");
    let (fixed, moving) = (Arm::atlas_as_drawn(Tendon::Rigid)?, girdle_arm()?);
    let mut found = Vec::new();
    for rotation in [
        -60.0, -50.0, -40.0, -30.0, -20.0, -10.0, 0.0, 15.0, 30.0, 45.0,
    ] {
        let at = |arm: &Arm| -> Result<f64, Box<dyn Error>> {
            let q = pose(
                arm,
                &[("shoulder_rotation", rotation), ("elbow_flexion", 90.0)],
            )?;
            moment_arm(arm, "deltoid_clavicular", "shoulder_rotation", &q)
        };
        let (f, m) = (at(&fixed)?, at(&moving)?);
        println!("{rotation}: {:.1} | {:.1}", f * 1e3, m * 1e3);
        found.push((rotation, f, m));
    }
    for (rotation, f, m) in found {
        if rotation >= -40.0 {
            assert!(f > 0.002, "fixed girdle at {rotation}: {:.1} mm", f * 1e3);
            assert!(m > 0.002, "moving girdle at {rotation}: {:.1} mm", m * 1e3);
        }
    }
    Ok(())
}

#[test]
fn the_scapula_slides_on_the_gliding_surface() -> TestResult {
    // The scapula's inferior angle (AI) and the root of its spine (TS)
    // against the scapulothoracic gliding surface, over the rhythm in the
    // plane of the body and forward. In the atlas they lie 8.8 and 12.7 mm
    // off the ribs, on serratus anterior and subscapularis (R18c section
    // 1.4); no measured standing value was found.
    let arm = girdle_arm()?;
    let girdle = arm.definition.girdle.as_ref().ok_or("no girdle")?;
    let surface = girdle
        .scapulothoracic
        .as_ref()
        .ok_or("no gliding surface")?;
    let scapula = arm.body("scapula").ok_or("no scapula")?;
    println!("elevation: AI | TS off the gliding surface (mm), abduction; flexion");
    let mut spread: Vec<(f64, f64)> = vec![(f64::INFINITY, f64::NEG_INFINITY); 2];
    for elevation in [0.0, 30.0, 60.0, 90.0, 120.0, 150.0] {
        let mut row = Vec::new();
        for coordinate in ["shoulder_abduction", "shoulder_flexion"] {
            let q = pose(&arm, &[(coordinate, elevation)])?;
            let kinematics = arm.model.skeleton().kinematics(&q)?;
            for (k, point) in surface.scapula_points.iter().enumerate() {
                let world = arm.carried(scapula, &Vector3::from(*point), &kinematics)?;
                let off = surface.radial_distance(&[world.x, world.y, world.z]);
                spread[k] = (spread[k].0.min(off), spread[k].1.max(off));
                row.push(format!("{:.1}", off * 1e3));
            }
        }
        println!(
            "{elevation}: {} | {}; {} | {}",
            row[0], row[1], row[2], row[3]
        );
    }
    let rest = arm.model.skeleton().kinematics(&arm.reference_pose())?;
    for (k, name) in ["AI", "TS"].into_iter().enumerate() {
        let world = arm.carried(scapula, &Vector3::from(surface.scapula_points[k]), &rest)?;
        println!(
            "{name}: {:.1} mm at rest; {:.1} to {:.1} mm over the rhythm",
            surface.radial_distance(&[world.x, world.y, world.z]) * 1e3,
            spread[k].0 * 1e3,
            spread[k].1 * 1e3
        );
    }
    // Shoulder round 3: with the posterior tilt at 0.20 degrees per degree
    // (the top of the measured range) AI stays 1.6 to 17.8 mm and TS 6.4 to
    // 8.0 mm off the surface; with the composite's 0.10, AI rose to 38.9 mm
    // by 150 degrees. Never inside it, never more than 20 mm off.
    for (low, high) in spread {
        assert!(low > 0.0 && high < 0.020, "{low} to {high}");
    }
    Ok(())
}

// Shoulder round 4 (`reports/shoulder-round4.md`).

#[test]
fn the_lower_serratus_works_where_klein_breteler_measured_it() -> TestResult {
    // kleinbreteler1996 (cited through the CC0 deposit veeger2024-4tu):
    // laser-diffraction sarcomere lengths in one embalmed man with the arm
    // at the side put parts 1 to 3, the lower serratus, at 0.95 to 0.97 of
    // optimal length (PCSA-weighted 0.96), with fibres of 16.43 cm and a
    // muscle 16.5 to 18.1 cm long. Before this round the lower serratus's
    // fibres were bounded by the atlas path to 6.26 cm and sat at 1.59.
    let arm = girdle_arm()?;
    let rest = arm.reference_pose();
    let lower = "serratus_anterior_inferior";
    let at_side = norm_fibre_length(&arm, lower, &rest)?;
    let length = common::path_length(&arm, lower, &rest)?;
    println!(
        "{lower}: {at_side:.3} of optimal at the side, path {:.1} mm",
        length * 1e3
    );
    assert!((0.95..=0.97).contains(&at_side), "{at_side}");
    // The path at rest lies between the cadaver's straight spans (15.4 to
    // 16.0 cm) less a centimetre and its wrapped lengths (16.5 to 17.2 cm)
    // plus one.
    assert!((0.144..=0.182).contains(&length), "{length}");
    // Each division's operating point and parameters, for the report.
    for muscle in [
        "serratus_anterior_superior",
        "serratus_anterior_middle",
        "serratus_anterior_inferior",
    ] {
        let index = arm.muscle(muscle).ok_or("no muscle")?;
        let p = &arm.model.muscles()[index].parameters;
        println!(
            "{muscle}: optimal fibre {:.2} cm, tendon {:.1} mm, {:.2} of optimal at the side",
            p.optimal_fiber_length * 1e2,
            p.tendon_slack_length * 1e3,
            norm_fibre_length(&arm, muscle, &rest)?
        );
    }
    Ok(())
}

#[test]
fn the_middle_serratus_works_where_klein_breteler_measured_it() -> TestResult {
    // kleinbreteler1996 (cited through the CC0 deposit veeger2024-4tu): parts
    // 4 to 9, the middle serratus, sit at 1.09 (0.90 to 1.23 over parts) of
    // optimal length with the arm at the side, fibres 11.02 cm, muscle 12.4
    // (7.9 to 15.7) cm, tendon 0 to 1.1 cm. Shoulder round 5 puts its rib end
    // where hers is (mapped onto the atlas); before, on the atlas path, it
    // sat at 0.95 with a 1 mm tendon.
    let arm = girdle_arm()?;
    let rest = arm.reference_pose();
    let middle = "serratus_anterior_middle";
    let at_side = norm_fibre_length(&arm, middle, &rest)?;
    let length = common::path_length(&arm, middle, &rest)?;
    let index = arm.muscle(middle).ok_or("no muscle")?;
    let tendon = arm.model.muscles()[index].parameters.tendon_slack_length;
    println!(
        "{middle}: {at_side:.3} of optimal at the side, path {:.1} mm, tendon {:.1} mm",
        length * 1e3,
        tendon * 1e3
    );
    assert!((1.08..=1.10).contains(&at_side), "{at_side}");
    // Her tendon lengths are 0 to 11 mm (muscle less fibre).
    assert!((0.0..=0.011).contains(&tendon), "{tendon}");
    Ok(())
}

#[test]
fn the_subscapularis_parts_insert_across_the_measured_footprint() -> TestResult {
    // gabardo2024: the subscapularis footprint is 37.3 (SD 4.6) mm from top
    // to bottom in 12 shoulders. Shoulder round 3's three bands, cut from
    // the atlas tendon's far end, had their end centres 15.3 mm apart; van
    // Beesel's footprint (vanbeesel2025) carried onto the atlas humerus and
    // scaled to gabardo2024's mean puts them 18 to 30 mm apart.
    let arm = Arm::atlas(Tendon::Rigid)?;
    let insertion = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        let muscle = arm
            .definition
            .muscles
            .iter()
            .find(|m| m.name == name)
            .ok_or("no muscle")?;
        let last = muscle.points.last().ok_or("no points")?;
        Ok(Vector3::from(last.at))
    };
    let span = (insertion("subscapularis_superior")? - insertion("subscapularis_inferior")?).norm();
    println!(
        "subscapularis insertion bands: {:.1} mm apart end to end",
        span * 1e3
    );
    assert!((0.018..=0.030).contains(&span), "{span}");
    Ok(())
}

/// Each muscle's share of the shoulder's abduction and adduction strength at
/// 60° of abduction (Holzbaur et al. 2007's posture), with the girdle fixed
/// and moving: its leverage, its force at the prime movers' voluntary
/// activation, and its moment (shoulder round 5, item 4).
fn strength_by_muscle(arm: &Arm, label: &str) -> Result<Vec<(String, f64)>, Box<dyn Error>> {
    let q = pose(arm, &[("shoulder_abduction", 60.0)])?;
    let index = arm
        .coordinate("shoulder_abduction")
        .ok_or("no coordinate")?;
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    let mut rows = Vec::new();
    println!("{label}: muscle | lever (mm) | force at 0.96 (N) | moment (N·m)");
    for muscle in arm.model.muscles() {
        let path = muscle
            .path
            .state_in(arm.model.skeleton(), &q, &kinematics)?;
        let lever = path.moment_arms[index];
        let force = muscle
            .parameters
            .equilibrium(path.length, 0.0, biomech_arm::strength::VOLUNTARY)?
            .tendon_force;
        if (lever * force).abs() > 0.5 {
            println!(
                "  {} | {:.1} | {force:.0} | {:.1}",
                muscle.name,
                lever * 1e3,
                lever * force
            );
        }
        rows.push((muscle.name.clone(), lever * force));
    }
    Ok(rows)
}

#[test]
fn shoulder_strength_at_60_degrees_muscle_by_muscle() -> TestResult {
    let fixed = strength_by_muscle(&Arm::atlas_as_drawn(Tendon::Rigid)?, "girdle fixed")?;
    let moving = strength_by_muscle(&girdle_arm()?, "girdle moving")?;
    let sum = |rows: &[(String, f64)], sign: f64| -> f64 {
        rows.iter()
            .map(|(_, m)| m * sign)
            .filter(|m| *m > 0.0)
            .sum()
    };
    let girdle_only: f64 = moving
        .iter()
        .filter(|(name, _)| GIRDLE_MUSCLES.contains(&name.as_str()))
        .map(|(_, m)| m.abs())
        .sum();
    println!(
        "abduction {:.1} / {:.1} N·m, adduction {:.1} / {:.1} N·m (fixed / moving); the girdle's own muscles carry {girdle_only:.1} N·m through the rhythm",
        sum(&fixed, 1.0),
        sum(&moving, 1.0),
        sum(&fixed, -1.0),
        sum(&moving, -1.0)
    );
    Ok(())
}

/// Hughes et al. 1999's men of 20 to 29 at 60 degrees of abduction (Kritzer
/// et al. 2024's supplementary tables 2 and 3, CC BY, secondary; the means
/// match [`HUGHES_1999_MEN`]): abduction 40 (SD 14) and adduction 84 (SD 22)
/// N·m, the elbow at 90 degrees.
const HUGHES_60: [(f64, f64); 2] = [(40.0, 14.0), (84.0, 22.0)];
/// The men of 20 to 29 that Hughes et al. 1999 tested: 60 men of 20 to 78
/// (abstract), tabulated by Kritzer et al. 2024 in five age bands (20–29,
/// 30–39, 40–49, 50–59, 60 and over), taken as 12 a band. Inferred: no
/// source read gives the count per band (shoulder round 7; round 6 took
/// six decades and 10).
const HUGHES_YOUNG_MEN: f64 = 12.0;

/// One study of healthy men's isometric shoulder strength at 60 degrees of
/// abduction, compared in its own posture and the men's mean size (shoulder
/// round 7). Holzbaur et al. 2007's men are compared one by one
/// ([`holzbaur_ratios_with`]) and are not in this table.
struct Study {
    name: &'static str,
    /// The men tested.
    men: f64,
    height: f64,
    mass: f64,
    /// The elbow's flexion in the test (degrees).
    elbow: f64,
    /// The abduction moment's mean and SD (N·m).
    abduction: (f64, f64),
    /// The adduction moment's mean and SD (N·m), if it was measured.
    adduction: Option<(f64, f64)>,
}

/// The studies of healthy men at 60 degrees beside Holzbaur's.
///
/// - Hughes et al. 1999 (`hughes1999`): Cybex II, the elbow at 90 degrees;
///   the sample's 1.72 m and 76 kg are both sexes' (Kritzer 2024, S1).
/// - MacDonell and Keir 2005 (`macdonell2005`, abstract and Kritzer 2024):
///   8 men, 30.4 (3.8) y, 1.79 m, 79.9 kg, Cybex II; abduction 67.5 (7.4)
///   N·m at 60 degrees; adduction not measured. The elbow's posture was not
///   found: taken straight (judgement; only the two-joint muscles at a
///   judged 0.3 depend on it).
/// - Saul et al. 2015 (proposed `saul2015strength`, J Appl Biomech 31:484,
///   full text; not the registry's `saul2015`): 5 men, 53.4 (6.3) y,
///   1.763 m, 80.9 kg; seated, the torso restrained, the hand braced,
///   Biodex System 3, Holzbaur's protocol (the elbow straight): 58.1 (14.9)
///   and 75.7 (18.3) N·m.
///
/// Not pooled, the arm's angle not being found: Mayer et al. 1994 (32 men),
/// Harbo et al. 2012 (93), Lannersten et al. 1993 (179), Kim et al. 2009
/// (107).
const STUDIES: [Study; 3] = [
    Study {
        name: "Hughes 1999, men of 20-29",
        men: HUGHES_YOUNG_MEN,
        height: 1.72,
        mass: 76.0,
        elbow: 90.0,
        abduction: HUGHES_60[0],
        adduction: Some(HUGHES_60[1]),
    },
    Study {
        name: "MacDonell and Keir 2005",
        men: 8.0,
        height: 1.79,
        mass: 79.9,
        elbow: 0.0,
        abduction: (67.5, 7.4),
        adduction: None,
    },
    Study {
        name: "Saul 2015",
        men: 5.0,
        height: 1.763,
        mass: 80.9,
        elbow: 0.0,
        abduction: (58.1, 14.9),
        adduction: Some((75.7, 18.3)),
    },
];

/// A change to the arm before it is scaled (the robustness checks).
type Adjust<'a> = &'a dyn Fn(&mut ArmDefinition);

/// The arm with `girdle`, adjusted by `adjust` and scaled to a man.
fn study_arm(
    girdle: Girdle,
    height: f64,
    mass: f64,
    adjust: Adjust,
) -> Result<Arm, Box<dyn Error>> {
    let mut definition = match girdle {
        Girdle::Fixed => common::variant::arm_definition()?,
        Girdle::Rhythm => serde_json::from_str::<ArmDefinition>(ATLAS_ARM_JSON)?,
    };
    adjust(&mut definition);
    Ok(Arm::assemble_with(
        definition.scaled(height, mass)?,
        Tendon::Rigid,
        girdle,
    )?)
}

/// The model's ratios to a study's means at 60 degrees, in its posture and
/// size: abduction, and adduction if measured.
fn study_ratios(
    study: &Study,
    girdle: Girdle,
    leverage: Leverage,
    adjust: Adjust,
) -> Result<(f64, Option<f64>), Box<dyn Error>> {
    let arm = study_arm(girdle, study.height, study.mass, adjust)?;
    let q = pose(
        &arm,
        &[("shoulder_abduction", 60.0), ("elbow_flexion", study.elbow)],
    )?;
    let (abduction, adduction) = strength_by(leverage, &arm, "shoulder_abduction", &q)?;
    Ok((
        abduction / study.abduction.0,
        study.adduction.map(|(mean, _)| adduction / mean),
    ))
}

/// The deltoid's parts given PCSA shares `shares` (front, middle, rear) in
/// place of those built, the deltoid's volume and fibre lengths kept: each
/// part's force scales as its share, over Σ sᵢ Lᵢ
/// (`muscle_parts::cross_section_shares`).
fn with_deltoid_shares(definition: &mut ArmDefinition, shares: [f64; 3]) {
    const PARTS: [&str; 3] = ["deltoid_clavicular", "deltoid_acromial", "deltoid_spinal"];
    const BUILT: [f64; 3] = [0.2732, 0.4730, 0.2538];
    let fibre = |name: &str| {
        definition
            .muscles
            .iter()
            .find(|m| m.name == name)
            .map_or(f64::NAN, |m| m.optimal_fibre_length)
    };
    let lengths = PARTS.map(fibre);
    let sum = |s: [f64; 3]| (0..3).map(|i| s[i] * lengths[i]).sum::<f64>();
    let k = sum(BUILT) / sum(shares);
    for muscle in &mut definition.muscles {
        if let Some(i) = PARTS.iter().position(|p| *p == muscle.name) {
            muscle.peak_force *= shares[i] / BUILT[i] * k;
        }
    }
}

/// A study's name, its men and the model's ratios to it (abduction, and
/// adduction if measured).
type StudyRatios = (&'static str, f64, (f64, Option<f64>));

/// The studies pooled, each weighted by its men (the owner's rule: a
/// default is the measured mean): each study's own ratio of model to
/// measured and their mean weighted by subjects; and the spread of the men
/// about the pooled mean (within each study and between them) as a
/// fraction of that mean; abduction first, then adduction.
struct Pooled {
    /// Each study's ratios (abduction, adduction if measured) and men.
    each: Vec<StudyRatios>,
    pooled: (f64, f64),
    spread: (f64, f64),
}

impl Pooled {
    /// The pooled ratios with study `left_out` left out.
    fn without(&self, left_out: &str) -> (f64, f64) {
        let kept: Vec<_> = self.each.iter().filter(|e| e.0 != left_out).collect();
        weighted(&kept)
    }
}

/// The ratios' means weighted by men, abduction over every study and
/// adduction over those that measured it.
fn weighted(each: &[&StudyRatios]) -> (f64, f64) {
    let (mut a, mut na, mut d, mut nd) = (0.0, 0.0, 0.0, 0.0);
    for (_, men, (abduction, adduction)) in each {
        a += men * abduction;
        na += men;
        if let Some(adduction) = adduction {
            d += men * adduction;
            nd += men;
        }
    }
    (a / na, d / nd)
}

/// The men's spread about the pooled mean, as a fraction of it: the
/// within-study and between-study sums of squares over all men less one.
fn pooled_spread(samples: &[(f64, f64, f64)]) -> (f64, f64) {
    let men: f64 = samples.iter().map(|s| s.0).sum();
    let mean = samples.iter().map(|s| s.0 * s.1).sum::<f64>() / men;
    let squares: f64 = samples
        .iter()
        .map(|(n, m, sd)| (n - 1.0) * sd * sd + n * (m - mean).powi(2))
        .sum();
    (mean, (squares / (men - 1.0)).sqrt())
}

/// The measured men's spread about their pooled mean at 60 degrees, as a
/// fraction of it (abduction, adduction): Holzbaur's men one by one, the
/// other studies' SDs, Hughes's young men counted as `hughes_men`.
fn measured_spread(hughes_men: f64) -> Result<[f64; 2], Box<dyn Error>> {
    // The measured spread: Holzbaur's men one by one, the others' SDs.
    let table = measurements("c_holzbaur2007mom_table1_max_isometric_moments.csv")?;
    let men: Vec<_> = table
        .iter()
        .filter(|row| {
            row.get("sex").map(String::as_str) == Some("male")
                && row.get("statistic").map(String::as_str) == Some("individual")
        })
        .collect();
    let mut spread = [0.0; 2];
    for (k, action) in ["shoulder_abduction", "shoulder_adduction"]
        .iter()
        .enumerate()
    {
        let values = men
            .iter()
            .map(|man| number(man, &format!("{action}_moment_Nm")))
            .collect::<Result<Vec<_>, _>>()?;
        let count = values.len() as f64;
        let m1 = values.iter().sum::<f64>() / count;
        let s1 = (values.iter().map(|v| (v - m1).powi(2)).sum::<f64>() / (count - 1.0)).sqrt();
        let mut samples = vec![(count, m1, s1)];
        for study in &STUDIES {
            let measured = if k == 0 {
                Some(study.abduction)
            } else {
                study.adduction
            };
            if let Some((mean, sd)) = measured {
                samples.push((men_of(study, hughes_men), mean, sd));
            }
        }
        let (mean, sd) = pooled_spread(&samples);
        spread[k] = sd / mean;
        println!(
            "{action} at 60 degrees, pooled over {} men: {mean:.1} (SD {sd:.1}) N·m",
            samples.iter().map(|s| s.0).sum::<f64>()
        );
    }
    Ok(spread)
}

/// A study's men, Hughes's counted as `hughes_men`.
fn men_of(study: &Study, hughes_men: f64) -> f64 {
    if study.name.starts_with("Hughes") {
        hughes_men
    } else {
        study.men
    }
}

fn pooled_60(girdle: Girdle, leverage: Leverage, adjust: Adjust) -> Result<Pooled, Box<dyn Error>> {
    let holzbaur = holzbaur_ratios_with(girdle, leverage, adjust)?;
    let mut each = vec![(
        "Holzbaur 2007",
        HOLZBAUR_MEN,
        (holzbaur.0, Some(holzbaur.1)),
    )];
    for study in &STUDIES {
        each.push((
            study.name,
            study.men,
            study_ratios(study, girdle, leverage, adjust)?,
        ));
    }
    let spread = measured_spread(HUGHES_YOUNG_MEN)?;
    let kept: Vec<_> = each.iter().collect();
    let pooled = Pooled {
        pooled: weighted(&kept),
        spread: (spread[0], spread[1]),
        each,
    };
    for (name, men, (abduction, adduction)) in &pooled.each {
        println!(
            "  {name} (n {men}): abduction {abduction:.2}, adduction {}",
            adduction.map_or("not measured".into(), |a| format!("{a:.2}"))
        );
    }
    println!(
        "{girdle:?}, {leverage:?}: pooled {:.2} / {:.2} (abduction / adduction; one pooled SD is {:.2} / {:.2} of the mean)",
        pooled.pooled.0, pooled.pooled.1, pooled.spread.0, pooled.spread.1
    );
    Ok(pooled)
}

/// Holzbaur et al. 2007's men.
const HOLZBAUR_MEN: f64 = 5.0;

#[test]
fn shoulder_strength_against_every_study_pooled_by_subjects() -> TestResult {
    // Shoulder rounds 6 and 7, item 1. Four studies of healthy men at 60
    // degrees of abduction (Holzbaur 2007, Hughes 1999's young men,
    // MacDonell and Keir 2005, Saul 2015), each compared like for like (its
    // own posture and size), their ratios weighted by subjects. The check:
    // the like-for-like model (girdle moving, leverage about the
    // glenohumeral joint) lies within one pooled SD of the pooled men, both
    // ways. Each study's own comparison is printed; Holzbaur's and Hughes's
    // keep their own tests.
    let none: Adjust = &|_| {};
    let fixed = pooled_60(Girdle::Fixed, Leverage::Coordinate, none)?;
    let moving = pooled_60(Girdle::Rhythm, Leverage::Coordinate, none)?;
    let held = pooled_60(Girdle::Rhythm, Leverage::Glenohumeral, none)?;
    for (label, found) in [
        ("fixed", &fixed),
        ("moving", &moving),
        ("glenohumeral", &held),
    ] {
        println!(
            "{label}: pooled abduction {:.2}, adduction {:.2}",
            found.pooled.0, found.pooled.1
        );
    }
    // How robust the pass is (reported): each study left out in turn, and
    // the deltoid's part shares as the atlas draws them or as Langenderfer
    // et al. 2004's cadavers alone give them.
    for (name, _, _) in &held.each {
        let (a, d) = held.without(name);
        println!("without {name}: abduction {a:.2}, adduction {d:.2}");
    }
    // Hughes's young men counted as 10 (round 6's inference) in place of 12.
    let recounted: Vec<_> = held
        .each
        .iter()
        .map(|(name, men, r)| {
            (
                *name,
                if name.starts_with("Hughes") {
                    10.0
                } else {
                    *men
                },
                *r,
            )
        })
        .collect();
    let (a, d) = weighted(&recounted.iter().collect::<Vec<_>>());
    let bound = measured_spread(10.0)?;
    println!(
        "Hughes's young men as 10: abduction {a:.2} against 1 ± {:.2}, adduction {d:.2} against 1 ± {:.2}",
        bound[0], bound[1]
    );
    for (label, shares) in [
        ("the atlas's deltoid shares", [0.212, 0.320, 0.466]),
        ("Langenderfer 2004's shares alone", [0.311, 0.421, 0.267]),
    ] {
        let adjust = move |d: &mut ArmDefinition| with_deltoid_shares(d, shares);
        let found = pooled_60(Girdle::Rhythm, Leverage::Glenohumeral, &adjust)?;
        println!(
            "with {label}: abduction {:.2}, adduction {:.2} (the bound is 1 - {:.2})",
            found.pooled.0, found.pooled.1, held.spread.0
        );
    }
    assert!(
        (held.pooled.0 - 1.0).abs() <= held.spread.0,
        "abduction {:.2} against 1 ± {:.2}",
        held.pooled.0,
        held.spread.0
    );
    assert!(
        (held.pooled.1 - 1.0).abs() <= held.spread.1,
        "adduction {:.2} against 1 ± {:.2}",
        held.pooled.1,
        held.spread.1
    );
    Ok(())
}

#[test]
fn glenohumeral_strength_with_the_moving_girdle() -> TestResult {
    // Shoulder round 6, item 3: with the girdle moving, each muscle's
    // leverage about the glenohumeral joint at the rhythm's posture, as the
    // held-arm protocols measure. The shoulder blade's own muscles carry
    // nothing about it.
    let arm = girdle_arm()?;
    let q = pose(&arm, &[("shoulder_abduction", 60.0)])?;
    let (geared_up, geared_down) = strength_as(&arm, "shoulder_abduction", &q, Protocol::Shoulder)?;
    let (up, down) = biomech_arm::strength::glenohumeral_strength(
        &arm,
        "shoulder_abduction",
        &q,
        Protocol::Shoulder,
    )?;
    println!(
        "atlas man at 60 degrees, girdle moving: abduction {geared_up:.1} geared, {up:.1} about the glenohumeral joint; adduction {geared_down:.1} geared, {down:.1} about it (N·m)"
    );
    let index = arm
        .coordinate("shoulder_abduction")
        .ok_or("no coordinate")?;
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    for name in GIRDLE_MUSCLES {
        let muscle = &arm.model.muscles()[arm.muscle(name).ok_or("no muscle")?];
        let unit = muscle
            .path
            .unit_tension_forces(arm.model.skeleton(), &kinematics)?;
        let lever = arm
            .model
            .skeleton()
            .generalized_force_held(&q, &unit.forces)?[index];
        assert!(lever.abs() < 1e-12, "{name}: {lever}");
    }
    // With the girdle fixed the two are the same.
    let fixed = Arm::atlas_as_drawn(Tendon::Rigid)?;
    let q = pose(&fixed, &[("shoulder_abduction", 60.0)])?;
    assert_eq!(
        strength_as(&fixed, "shoulder_abduction", &q, Protocol::Shoulder)?,
        biomech_arm::strength::glenohumeral_strength(
            &fixed,
            "shoulder_abduction",
            &q,
            Protocol::Shoulder
        )?
    );
    let (abduction, adduction) = holzbaur_ratios_about(Girdle::Rhythm, Leverage::Glenohumeral)?;
    println!("Holzbaur, glenohumeral: abduction {abduction:.2}, adduction {adduction:.2}");
    Ok(())
}
