//! Carpus round 6: flexor carpi ulnaris's lever through the pisiform, against
//! the pisiform's measured motion and FCU's measured levers, on the model or
//! on the variant `KENOMA_VARIANT` names (`carpus-ct-bias`; since carpus
//! round 7 the measured pisiform is the default, and `pisiform-on-row`,
//! `pisiform-atlas-seat` and `pisiform-ligament-slack` measure the old rule,
//! the atlas's pisiform seat and the slack-capable ligaments;
//! reports/carpus-round6.md, carpus-round7.md).
//!
//! - The pisiform's turns against the radius at the wrist angles of
//!   `moojen2001` (spiral CT of living wrists, read in the authors' thesis,
//!   Table VI-I). The model's coupling, where measured, comes from the Brown
//!   carpal database (`akhbari2019`), so Moojen's wrists are an independent
//!   check.
//! - The distance from the pisiform's distal pole to the hook of the hamate,
//!   the span the pisohamate ligament crosses, by wrist angle, against the
//!   Brown database (`tools/research/cr6/out_pisiform_kinematics.json`).
//! - FCU's flexion lever against `loren1996`'s neutral-forearm fit and the
//!   pooled tendon-excursion mean (R30a), and where FCU's deviation lever
//!   changes sign against `loren1996`'s 21.4°.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::path::{Path, PathBuf};

use biomech::model::Tendon;
use biomech_arm::Arm;
use common::{measurements, moment_arm, number, pose, TestResult};
use nalgebra::{DVector, Matrix3, Vector3};

/// The two heads of FCU in the model.
const HEADS: [&str; 2] = ["flexor_carpi_ulnaris", "flexor_carpi_ulnaris_ulnar"];
/// World = W atlas (`crates/arm_builder/src/atlas.rs`).
const W: [[f64; 3]; 3] = [[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]];
/// The window for a mean of a measured distribution: two standard
/// deviations, as for Garland's twelve levers
/// (`atlas_forearm.rs`, `wrist_moment_arms_compared_with_measurements`).
const WINDOW_SD: f64 = 2.0;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// An atlas bone's vertices where the model draws it (world metres).
fn seated(file: &str) -> Result<Vec<Vector3<f64>>, Box<dyn Error>> {
    let definition = common::variant::arm_definition()?;
    let carpus = definition.carpus.as_ref().ok_or("no carpus")?;
    let w = Matrix3::from_fn(|i, j| W[i][j]);
    let (r, t) = carpus
        .placement(file)
        .ok_or_else(|| format!("{file} is not seated"))?;
    let path = root()
        .join("models/atlas/bodyparts3d/original/release4.0_isa_obj99")
        .join(format!("{file}.obj"));
    let mesh = biomech::geometry::obj::parse_obj(&std::fs::read_to_string(&path)?)?;
    Ok(mesh
        .vertices()
        .iter()
        .map(|v| r * (w * v * 1e-3) + t)
        .collect())
}

/// The wrist's anatomical directions in the model: palmar along the
/// deviation axis (towards the pisiform from the triquetrum), distal
/// perpendicular to both wrist axes (away from the elbow), ulnar completing
/// them (towards the pisiform from the capitate).
struct Directions {
    distal: Vector3<f64>,
    palmar: Vector3<f64>,
}

fn directions(arm: &Arm) -> Result<Directions, Box<dyn Error>> {
    let definition = common::variant::arm_definition()?;
    let carpus = definition.carpus.as_ref().ok_or("no carpus")?;
    let mean = |v: &[Vector3<f64>]| v.iter().sum::<Vector3<f64>>() / v.len() as f64;
    let towards = mean(&seated("FJ3382")?) - mean(&seated("FJ3390")?);
    let deviation = Vector3::from(carpus.deviation_axis).normalize();
    let palmar = if deviation.dot(&towards) > 0.0 {
        deviation
    } else {
        -deviation
    };
    let flexion = Vector3::from(carpus.flexion_axis).normalize();
    let mut distal = palmar.cross(&flexion).normalize();
    let elbow = arm.body("radius").ok_or("no radius")?.reference_origin;
    if distal.dot(&(Vector3::from(carpus.radiocarpal_centre) - elbow)) < 0.0 {
        distal = -distal;
    }
    Ok(Directions { distal, palmar })
}

/// The pisiform's turn against the radius in pose `q`, degrees: (flexion,
/// ulnar deviation), the attitude vector's components (`moojen2001`'s
/// convention) about the wrist's flexion and deviation axes, signed as the
/// wrist's own coordinates.
fn pisiform_turns(arm: &Arm, q: &DVector<f64>) -> Result<(f64, f64), Box<dyn Error>> {
    let definition = common::variant::arm_definition()?;
    let carpus = definition.carpus.as_ref().ok_or("no carpus")?;
    let k = arm.model.skeleton().kinematics(q)?;
    let radius = arm.body("radius").ok_or("no radius")?;
    let pisiform = arm.body("pisiform").ok_or("no pisiform body")?;
    let hand = arm.body("hand").ok_or("no hand")?;
    let attitude = |body: &biomech_arm::Body, k: &biomech::multibody::Kinematics| {
        let r = k.rotation(radius.link)?.transpose() * k.rotation(body.link)?;
        let angle = ((r.trace() - 1.0) / 2.0).clamp(-1.0, 1.0).acos();
        let w = Vector3::new(
            r[(2, 1)] - r[(1, 2)],
            r[(0, 2)] - r[(2, 0)],
            r[(1, 0)] - r[(0, 1)],
        );
        let v = if w.norm() > 1e-12 {
            w.normalize() * angle.to_degrees()
        } else {
            Vector3::zeros()
        };
        Ok::<_, Box<dyn Error>>(v)
    };
    // The axes' signs: the hand's own turn under a positive coordinate.
    let flexion = Vector3::from(carpus.flexion_axis).normalize();
    let deviation = Vector3::from(carpus.deviation_axis).normalize();
    let probe = |name: &str| -> Result<f64, Box<dyn Error>> {
        let q = pose(arm, &[(name, 10.0)])?;
        let k = arm.model.skeleton().kinematics(&q)?;
        let v = attitude(hand, &k)?;
        let axis = if name == "wrist_flexion" {
            flexion
        } else {
            deviation
        };
        Ok(v.dot(&axis).signum())
    };
    let (sf, sd) = (probe("wrist_flexion")?, probe("wrist_deviation")?);
    let v = attitude(pisiform, &k)?;
    Ok((sf * v.dot(&flexion), sd * v.dot(&deviation)))
}

#[test]
fn pisiform_turns_compared_with_moojen_2001_in_living_wrists() -> TestResult {
    // moojen2001, Table VI-I (read in the authors' 2003 thesis, chapter 6):
    // the pisiform's rotation against the radius, attitude-vector
    // components, at the capitate's angle φc; deviation in 10 or 11 living
    // wrists (7 men, 4 women, 32 years on average), flexion and extension
    // in 5; spiral CT matched to the neutral scan (under 0.4° and 0.5 mm).
    // Signs as printed: flexion negative, extension positive; ulnar
    // deviation negative, radial positive (`i_pisiform_motion.csv`, whose
    // wrist angles are in the model's convention).
    let table = measurements("i_pisiform_motion.csv")?;
    let mut rows = Vec::new();
    for row in table
        .iter()
        .filter(|r| r.get("source_id").map(String::as_str) == Some("moojen2001"))
    {
        let quantity = row.get("quantity").map(String::as_str).unwrap_or_default();
        let turn = if quantity.starts_with("pisiform flexion-extension") {
            "flexion"
        } else if quantity.starts_with("pisiform ulnar-radial deviation") {
            "deviation"
        } else {
            continue;
        };
        rows.push((
            turn,
            number(row, "wrist_flexion_deg")?,
            number(row, "wrist_ulnar_deviation_deg")?,
            number(row, "n_wrists")?,
            -number(row, "value")?,
            number(row, "sd")?,
        ));
    }
    assert_eq!(
        rows.len(),
        32,
        "moojen2001's sixteen positions, two turns each"
    );
    // Like for like: the model's hand turns exactly by its two coordinates
    // (the series wrist), as Moojen's φc is the capitate's turn; the
    // forearm's rotation does not move the wrist's joints. The window is two
    // SD (judged, as for the measured levers); Moojen's pronation–
    // supination of the pisiform is not compared (the model's pisiform has
    // no turn about the forearm's axis).
    let arm = common::variant::arm(Tendon::Rigid)?;
    let mut far = Vec::new();
    println!(
        "pisiform turn at wrist flexion, ulnar deviation | model | moojen2001 (SD), n | SDs \
         (flexion and ulnar deviation positive)"
    );
    for (turn, fe, ud, n, measured, sd) in rows {
        let q = pose(&arm, &[("wrist_flexion", fe), ("wrist_deviation", ud)])?;
        let (flex, ulnar) = pisiform_turns(&arm, &q)?;
        let model = if turn == "flexion" { flex } else { ulnar };
        let z = (model - measured) / sd;
        println!(
            "{turn} at {fe:+.0}°, {ud:+.0}° | {model:+.1} | {measured:+.1} ({sd}), {n} | {z:+.2}"
        );
        if z.abs() > WINDOW_SD {
            far.push(format!("{turn} at {fe:+.0}°, {ud:+.0}°: {z:+.2} SD"));
        }
    }
    assert!(far.is_empty(), "beyond two SD of moojen2001: {far:?}");
    Ok(())
}

#[test]
fn the_pisohamate_span_keeps_its_length_as_in_the_brown_database() -> TestResult {
    // The Brown carpal database (akhbari2019; 60 wrists of 30 living
    // volunteers, 15 women and 15 men, static CT in many positions): the
    // change, from each wrist's neutral scan, of the distance from the
    // pisiform's distal pole (its most distal vertex) to the hook of the
    // hamate (the hamate's most palmar vertex), binned by the capitate's
    // angle against the radius; each bin's median and the SD over its
    // positions (`tools/research/cr6/pisiform_kinematics.py`). The span is
    // the one FCU's continuation, the pisohamate ligament, crosses; the
    // measurement holds it within 2 mm of its neutral length over the range.
    // The model is measured alike at each bin's median angles. Window: two
    // SD (judged).
    let text =
        std::fs::read_to_string(root().join("tools/research/cr6/out_pisiform_kinematics.json"))?;
    let table: serde_json::Value = serde_json::from_str(&text)?;
    let bins = table["bins"].as_array().ok_or("no bins")?;
    let arm = common::variant::arm(Tendon::Rigid)?;
    let d = directions(&arm)?;
    let pisiform = seated("FJ3382")?;
    let hamate = seated("FJ3367")?;
    let extreme = |points: &[Vector3<f64>], along: &Vector3<f64>| {
        points
            .iter()
            .copied()
            .max_by(|a, b| a.dot(along).total_cmp(&b.dot(along)))
            .ok_or("no vertices")
    };
    let (pole, hook) = (extreme(&pisiform, &d.distal)?, extreme(&hamate, &d.palmar)?);
    let pisiform_body = arm.body("pisiform").ok_or("no pisiform body")?;
    let hand = arm.body("hand").ok_or("no hand")?;
    let span = |q: &DVector<f64>| -> Result<f64, Box<dyn Error>> {
        let k = arm.model.skeleton().kinematics(q)?;
        Ok((arm.carried(pisiform_body, &pole, &k)? - arm.carried(hand, &hook, &k)?).norm() * 1e3)
    };
    let neutral = span(&pose(&arm, &[])?)?;
    println!(
        "pole to hook in the neutral pose: model {neutral:.1} mm | Brown {} mm (mean of 60 wrists)",
        table["pole_to_hook"]["neutral_mm_mean"]
    );
    let mut far = Vec::new();
    println!("bin (n) at flexion, ulnar deviation | model change | measured median (SD) | SDs");
    for bin in bins {
        let number = |key: &str| bin[key].as_f64().ok_or_else(|| format!("no {key}"));
        let (fe, ud) = (number("wrist_FE")?, number("wrist_UD")?);
        let (measured, sd) = (
            number("pole_to_hook_change_mm")?,
            number("pole_to_hook_change_sd_mm")?,
        );
        let model = span(&pose(
            &arm,
            &[("wrist_flexion", fe), ("wrist_deviation", ud)],
        )?)? - neutral;
        let z = (model - measured) / sd;
        println!(
            "{} ({}) at {fe:+.1}°, {ud:+.1}° | {model:+.2} mm | {measured:+.2} ({sd}) | {z:+.2}",
            bin["bin"], bin["n"]
        );
        if z.abs() > WINDOW_SD {
            far.push(format!("{}: {z:+.2} SD", bin["bin"]));
        }
    }
    assert!(
        far.is_empty(),
        "beyond two SD of the Brown database: {far:?}"
    );
    Ok(())
}

/// FCU's lever about `coordinate` in pose `q`, the two heads weighted by
/// peak force, mm.
fn fcu_lever(arm: &Arm, coordinate: &str, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    let (mut sum, mut total) = (0.0, 0.0);
    for head in HEADS {
        let index = arm.muscle(head).ok_or("no FCU head")?;
        let force = arm.model.muscles()[index].parameters.max_isometric_force;
        sum += force * moment_arm(arm, head, coordinate, q)?;
        total += force;
    }
    Ok(sum / total * 1e3)
}

#[test]
fn fcu_flexion_lever_compared_with_loren_1996_and_the_pooled_measurements() -> TestResult {
    // loren1996 (5 fresh cadaver arms, tendon excursion under 500 g, elbow
    // 90°; appendix, read in full by R30a): FCU's flexion lever in the
    // neutral forearm, 14.0 − 0.028x mm with x degrees of extension; its
    // peak 16.8 (SE 1.4) at 20° (SE 17) of flexion, so a spread of 1.4 × √5 =
    // 3.1 mm (judged, as R30a judged the deviation lever's). The mean over
    // the range against R30a's pooled tendon-excursion value: garland2018
    // 11.3 (n 10), friden2004 10.6 (n 10) and loren1996 14.0 (n 5), 11.56 mm,
    // total SD 2.51 (derived). The model's range is 60° either way in 10°
    // steps (judged; the studies' ranges are each specimen's own). Elbow 90°,
    // forearm neutral; window two SD.
    const LOREN_SD_MM: f64 = 3.1;
    const POOLED_MM: (f64, f64) = (11.56, 2.51);
    let arm = common::variant::arm(Tendon::Rigid)?;
    let at = |flexion: f64| -> Result<f64, Box<dyn Error>> {
        let q = pose(
            &arm,
            &[
                ("elbow_flexion", 90.0),
                ("forearm_pronation", 0.0),
                ("wrist_flexion", flexion),
            ],
        )?;
        fcu_lever(&arm, "wrist_flexion", &q)
    };
    let mut far = Vec::new();
    let (mut sum, mut count) = (0.0, 0.0);
    println!("wrist flexion | model | loren1996 neutral fit (mm)");
    for step in -6..=6 {
        let flexion = 10.0 * f64::from(step);
        let model = at(flexion)?;
        let loren = 14.0 + 0.028 * flexion;
        println!("{flexion:+.0}° | {model:.1} | {loren:.1}");
        sum += model;
        count += 1.0;
        if flexion == 0.0 || flexion == 20.0 {
            let z = (model - loren) / LOREN_SD_MM;
            println!("  at {flexion:.0}°: {z:+.2} SD");
            if z.abs() > WINDOW_SD {
                far.push(format!("at {flexion:.0}°: {z:+.2} SD"));
            }
        }
    }
    let mean = sum / count;
    let z = (mean - POOLED_MM.0) / POOLED_MM.1;
    println!(
        "mean over 60° either way: model {mean:.2} mm | pooled {} ({}) | {z:+.2} SD",
        POOLED_MM.0, POOLED_MM.1
    );
    if z.abs() > WINDOW_SD {
        far.push(format!("mean: {z:+.2} SD"));
    }
    assert!(far.is_empty(), "beyond two SD: {far:?}");
    Ok(())
}

#[test]
fn fcu_deviation_lever_changes_sign_where_loren_1996_measured() -> TestResult {
    // loren1996's neutral-forearm fit, 23.0 − 0.24x − 4.0e-6x⁵ mm (x degrees
    // of ulnar deviation), crosses zero at 21.4° (R30a, derived). With the
    // spread R30a judged for the lever (4.7 mm), the fit lies within two SD
    // of zero from 18.7° to 23.2° of ulnar deviation (derived here: where it
    // equals ±9.4 mm), the window for the model's crossing. The model is
    // swept to the end of its ulnar range, 40°, in 0.5° steps; elbow 90°,
    // forearm neutral.
    const WINDOW_DEG: [f64; 2] = [18.7, 23.2];
    let loren = |x: f64| 23.0 - 0.24 * x - 4.0e-6 * x.powi(5);
    let bisect = |target: f64| {
        let (mut lo, mut hi) = (0.0_f64, 40.0_f64);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if loren(mid) > target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    };
    // The window as stated is what the fit gives.
    assert!(
        (bisect(9.4) - WINDOW_DEG[0]).abs() < 0.05,
        "{}",
        bisect(9.4)
    );
    assert!(
        (bisect(-9.4) - WINDOW_DEG[1]).abs() < 0.05,
        "{}",
        bisect(-9.4)
    );
    assert!((bisect(0.0) - 21.4).abs() < 0.05, "{}", bisect(0.0));
    let arm = common::variant::arm(Tendon::Rigid)?;
    let lever = |deviation: f64| -> Result<f64, Box<dyn Error>> {
        let q = pose(
            &arm,
            &[
                ("elbow_flexion", 90.0),
                ("forearm_pronation", 0.0),
                ("wrist_deviation", deviation),
            ],
        )?;
        fcu_lever(&arm, "wrist_deviation", &q)
    };
    let mut previous = (0.0, lever(0.0)?);
    let mut crossing = None;
    for step in 1..=80 {
        let deviation = 0.5 * f64::from(step);
        let now = lever(deviation)?;
        if previous.1 > 0.0 && now <= 0.0 {
            crossing = Some(previous.0 + 0.5 * previous.1 / (previous.1 - now));
            break;
        }
        previous = (deviation, now);
    }
    println!(
        "FCU's deviation lever, neutral forearm: at 40° ulnar {:.1} mm; crosses zero at {} \
         (loren1996: 21.4°, window {:?})",
        lever(40.0)?,
        crossing.map_or("no angle up to 40°".to_string(), |x| format!("{x:.1}°")),
        WINDOW_DEG
    );
    let inside = crossing.is_some_and(|x| (WINDOW_DEG[0]..=WINDOW_DEG[1]).contains(&x));
    assert!(inside, "crossing {crossing:?} outside {WINDOW_DEG:?}");
    Ok(())
}
