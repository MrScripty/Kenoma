//! Own-mesh stage 10: each of Ackland et al. (2008)'s thirty-four
//! comparisons of a muscle part's largest moment arm (`ackland2008`, table
//! 1) as its own test, against Ackland's own spread between specimens.
//!
//! `atlas_shoulder`'s two aggregate tests (`shoulder_moment_arms_compared_
//! with_ackland_2008`, fixed girdle; `girdle_moment_arms_compared_with_
//! ackland_2008`, moving girdle) pin two lists of the comparisons the model
//! disagrees with. Since own-mesh stage 9 both fail on a mix of losses and
//! gains, so a later change to any one comparison no longer shows; they are
//! kept unchanged. Here each comparison is one test, so that a change in
//! either direction shows by name.
//!
//! **The comparison** is the aggregate's: the model's moment arm about the
//! same coordinate, at the angle of its humerus against the trunk at which
//! Ackland's specimens' mean moment arm was largest in magnitude (coronal-
//! plane abduction, sagittal-plane flexion; 2.5° to 120°, latissimus dorsi
//! and teres major from 10°), with the shoulder blade fixed and with it
//! moving by the model's rhythm (the like-for-like one: Ackland's rig turned
//! the scapula 1° for every 2° of the humerus beyond 30°).
//!
//! **Ackland's spread** (read in full on PMC2644775, 2026-12-02): "The
//! standard deviation of each moment arm across the eight specimens was
//! computed and used as the measure of the dispersion of results" (Data
//! analysis), but table 1 prints means only and figures 3 to 5 draw the
//! means without bars. The text prints the SD of six of the thirty-four
//! largest moment arms (Results and Discussion): the anterior and posterior
//! supraspinatus in flexion, 41.8 ± 2.6 and 43.5 ± 3.1 mm; the middle
//! deltoid in flexion, 12.2 ± 3.2 mm; teres major's "peak adduction and
//! extensor moment arms of 46.1 ± 2.3 mm and 54.4 ± 3.5 mm"; the superior
//! pectoralis major in flexion, 53.7 ± 2.1 mm. Those six use their own SD;
//! the other twenty-eight use the largest SD Ackland prints, 3.5 mm
//! (constructed: no band is wider than a spread Ackland measured; the six
//! lie between 2.1 and 3.5 mm whatever the size of the moment arm). The SD
//! of every comparison is a data request (`data-requests.md` 1.OM10).
//!
//! **The band** is two SDs either side of Ackland's mean (constructed, the
//! convention of R54a's and own-mesh stage 9's measured site checks: a
//! model within it reads as one more specimen). Eight specimens, four men
//! and four women, 81 to 98 years, fresh-frozen; tendon excursion; each
//! moment arm scaled to the specimens' mean head radius (not printed; the
//! model's is not scaled). The sexes are equal in number, so the mean
//! weights them equally.
//!
//! **Pectoralis major and latissimus dorsi** were not pulled along their
//! specimens' own lines: "Lines-of-action were determined using a
//! computational model as described elsewhere (Garner & Pandy, 2001)",
//! through holes in Perspex plates, and the Discussion names it a limitation
//! that they "were based on the anatomy of the Visual Human Male ... and
//! were not representative of specimen-specific anatomy". Their comparisons
//! are with tendon excursion on the specimens' humeri along one man's
//! modelled lines (recorded at each such test).
//!
//! Each test's verdict on own-mesh stage 10's default is pinned in its
//! doc comment: a pass, or an honest failure with its trace. Never widen a
//! band to make one pass.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::sync::OnceLock;

use biomech::model::Tendon;
use biomech_arm::{Arm, Girdle};
use common::{measurements, moment_arm, number, pose, TestResult};

/// The largest SD of a largest moment arm that Ackland prints, metres.
const LARGEST_PRINTED_SD: f64 = 0.0035;
/// The band, in SDs either side of the measured mean.
const BAND_SD: f64 = 2.0;

/// The SDs Ackland's text prints, by part and motion, metres.
const PRINTED_SD: [(&str, &str, &str, f64); 6] = [
    ("supraspinatus", "anterior", "flexion", 0.0026),
    ("supraspinatus", "posterior", "flexion", 0.0031),
    ("deltoid", "middle", "flexion", 0.0032),
    ("teres major", "", "coronal-plane abduction", 0.0023),
    ("teres major", "", "flexion", 0.0035),
    ("pectoralis major", "superior", "flexion", 0.0021),
];

/// Ackland's part, the model's line for it.
const PARTS: [(&str, &str, &str); 17] = [
    ("deltoid", "anterior", "deltoid_clavicular"),
    ("deltoid", "middle", "deltoid_acromial"),
    ("deltoid", "posterior", "deltoid_spinal"),
    ("supraspinatus", "anterior", "supraspinatus"),
    ("supraspinatus", "posterior", "supraspinatus"),
    ("infraspinatus", "superior", "infraspinatus_superior"),
    ("infraspinatus", "inferior", "infraspinatus_inferior"),
    ("subscapularis", "superior", "subscapularis_superior"),
    ("subscapularis", "middle", "subscapularis_middle"),
    ("subscapularis", "inferior", "subscapularis_inferior"),
    ("teres minor", "", "teres_minor"),
    ("teres major", "", "teres_major"),
    ("pectoralis major", "superior", "pectoralis_major_clavicular"),
    ("pectoralis major", "middle", "pectoralis_major_sternocostal"),
    ("pectoralis major", "inferior", "pectoralis_major_abdominal"),
    ("latissimus dorsi", "middle", "latissimus_dorsi_middle"),
    ("latissimus dorsi", "inferior", "latissimus_dorsi_inferior"),
];

const MOTIONS: [(&str, &str); 2] = [
    ("coronal-plane abduction", "shoulder_abduction"),
    ("flexion", "shoulder_flexion"),
];

/// One comparison: Ackland's part and motion, the angle, the measured mean
/// and SD, whether the SD is printed, and the model's moment arm (metres).
#[derive(Clone, Debug)]
struct Comparison {
    muscle: &'static str,
    part: &'static str,
    motion: &'static str,
    angle: f64,
    measured: f64,
    sd: f64,
    printed: bool,
    model: f64,
}

fn compare(girdle: Girdle) -> Result<Vec<Comparison>, Box<dyn Error>> {
    let arm = Arm::atlas_with(Tendon::Rigid, girdle)?;
    let table = measurements("a_ackland2008_table1_shoulder_moment_arm_extrema.csv")?;
    let mut out = Vec::new();
    for (muscle, part, line) in PARTS {
        for (motion, coordinate) in MOTIONS {
            let row = table
                .iter()
                .find(|row| {
                    row.get("muscle").map(String::as_str) == Some(muscle)
                        && row.get("sub_region").map(String::as_str) == Some(part)
                        && row.get("motion").map(String::as_str) == Some(motion)
                })
                .ok_or_else(|| format!("no row for {muscle} {part} {motion}"))?;
            let (measured, angle) = (
                number(row, "max_moment_arm_m")?,
                number(row, "angle_at_max_orig")?,
            );
            let printed = PRINTED_SD
                .iter()
                .find(|(m, p, w, _)| *m == muscle && *p == part && *w == motion)
                .map(|(.., sd)| *sd);
            let model = moment_arm(&arm, line, coordinate, &pose(&arm, &[(coordinate, angle)])?)?;
            out.push(Comparison {
                muscle,
                part,
                motion,
                angle,
                measured,
                sd: printed.unwrap_or(LARGEST_PRINTED_SD),
                printed: printed.is_some(),
                model,
            });
        }
    }
    Ok(out)
}

/// The comparisons with the girdle fixed and moving, found once for every
/// test of this file.
fn comparisons(girdle: Girdle) -> Result<&'static [Comparison], Box<dyn Error>> {
    static FIXED: OnceLock<Result<Vec<Comparison>, String>> = OnceLock::new();
    static MOVING: OnceLock<Result<Vec<Comparison>, String>> = OnceLock::new();
    let cell = match girdle {
        Girdle::Fixed => &FIXED,
        Girdle::Rhythm => &MOVING,
    };
    match cell.get_or_init(|| compare(girdle).map_err(|error| error.to_string())) {
        Ok(found) => Ok(found),
        Err(error) => Err(error.clone().into()),
    }
}

/// The model's moment arm for Ackland's `muscle` `part` in `motion`, with
/// the girdle `girdle`, within two of Ackland's SDs of the measured mean.
fn check(girdle: Girdle, muscle: &str, part: &str, motion: &str) -> TestResult {
    let found = comparisons(girdle)?
        .iter()
        .find(|c| c.muscle == muscle && c.part == part && c.motion == motion)
        .ok_or_else(|| format!("no comparison {muscle} {part} {motion}"))?;
    let z = (found.model - found.measured) / found.sd;
    println!(
        "{muscle} {part}, {motion}, girdle {girdle:?}: model {:.1} mm at {}° against {:.1} mm, SD \
         {:.1} mm ({}); z {z:+.2}",
        found.model * 1e3,
        found.angle,
        found.measured * 1e3,
        found.sd * 1e3,
        if found.printed {
            "printed"
        } else {
            "the largest printed"
        }
    );
    assert!(
        z.abs() <= BAND_SD,
        "{muscle} {part}, {motion}, girdle {girdle:?}: model {:.1} mm against Ackland's {:.1} ± \
         {:.1} mm at {}° (z {z:+.2})",
        found.model * 1e3,
        found.measured * 1e3,
        found.sd * 1e3,
        found.angle
    );
    Ok(())
}

/// Every comparison, printed together (not a check: the tests below are).
#[test]
fn ackland_comparisons_listed() -> TestResult {
    for girdle in [Girdle::Fixed, Girdle::Rhythm] {
        for c in comparisons(girdle)? {
            println!(
                "{girdle:?}\t{} {}\t{}\t{}°\tmodel {:.1}\tmeasured {:.1}\tSD {:.1}{}\tz {:+.2}",
                c.muscle,
                c.part,
                c.motion,
                c.angle,
                c.model * 1e3,
                c.measured * 1e3,
                c.sd * 1e3,
                if c.printed { "" } else { "*" },
                (c.model - c.measured) / c.sd
            );
        }
    }
    Ok(())
}

macro_rules! comparison_tests {
    ($($(#[$meta:meta])* $test:ident: $girdle:ident, $muscle:literal, $part:literal, $motion:literal;)*) => {
        $(
            $(#[$meta])*
            #[test]
            fn $test() -> TestResult {
                check(Girdle::$girdle, $muscle, $part, $motion)
            }
        )*
    };
}

comparison_tests! {
    fixed_deltoid_anterior_abduction: Fixed, "deltoid", "anterior", "coronal-plane abduction";
    fixed_deltoid_anterior_flexion: Fixed, "deltoid", "anterior", "flexion";
    fixed_deltoid_middle_abduction: Fixed, "deltoid", "middle", "coronal-plane abduction";
    fixed_deltoid_middle_flexion: Fixed, "deltoid", "middle", "flexion";
    fixed_deltoid_posterior_abduction: Fixed, "deltoid", "posterior", "coronal-plane abduction";
    fixed_deltoid_posterior_flexion: Fixed, "deltoid", "posterior", "flexion";
    fixed_supraspinatus_anterior_abduction: Fixed, "supraspinatus", "anterior", "coronal-plane abduction";
    fixed_supraspinatus_anterior_flexion: Fixed, "supraspinatus", "anterior", "flexion";
    fixed_supraspinatus_posterior_abduction: Fixed, "supraspinatus", "posterior", "coronal-plane abduction";
    fixed_supraspinatus_posterior_flexion: Fixed, "supraspinatus", "posterior", "flexion";
    fixed_infraspinatus_superior_abduction: Fixed, "infraspinatus", "superior", "coronal-plane abduction";
    fixed_infraspinatus_superior_flexion: Fixed, "infraspinatus", "superior", "flexion";
    fixed_infraspinatus_inferior_abduction: Fixed, "infraspinatus", "inferior", "coronal-plane abduction";
    fixed_infraspinatus_inferior_flexion: Fixed, "infraspinatus", "inferior", "flexion";
    fixed_subscapularis_superior_abduction: Fixed, "subscapularis", "superior", "coronal-plane abduction";
    fixed_subscapularis_superior_flexion: Fixed, "subscapularis", "superior", "flexion";
    fixed_subscapularis_middle_abduction: Fixed, "subscapularis", "middle", "coronal-plane abduction";
    fixed_subscapularis_middle_flexion: Fixed, "subscapularis", "middle", "flexion";
    fixed_subscapularis_inferior_abduction: Fixed, "subscapularis", "inferior", "coronal-plane abduction";
    fixed_subscapularis_inferior_flexion: Fixed, "subscapularis", "inferior", "flexion";
    fixed_teres_minor_abduction: Fixed, "teres minor", "", "coronal-plane abduction";
    fixed_teres_minor_flexion: Fixed, "teres minor", "", "flexion";
    fixed_teres_major_abduction: Fixed, "teres major", "", "coronal-plane abduction";
    fixed_teres_major_flexion: Fixed, "teres major", "", "flexion";
    fixed_pectoralis_major_superior_abduction: Fixed, "pectoralis major", "superior", "coronal-plane abduction";
    fixed_pectoralis_major_superior_flexion: Fixed, "pectoralis major", "superior", "flexion";
    fixed_pectoralis_major_middle_abduction: Fixed, "pectoralis major", "middle", "coronal-plane abduction";
    fixed_pectoralis_major_middle_flexion: Fixed, "pectoralis major", "middle", "flexion";
    fixed_pectoralis_major_inferior_abduction: Fixed, "pectoralis major", "inferior", "coronal-plane abduction";
    fixed_pectoralis_major_inferior_flexion: Fixed, "pectoralis major", "inferior", "flexion";
    fixed_latissimus_dorsi_middle_abduction: Fixed, "latissimus dorsi", "middle", "coronal-plane abduction";
    fixed_latissimus_dorsi_middle_flexion: Fixed, "latissimus dorsi", "middle", "flexion";
    fixed_latissimus_dorsi_inferior_abduction: Fixed, "latissimus dorsi", "inferior", "coronal-plane abduction";
    fixed_latissimus_dorsi_inferior_flexion: Fixed, "latissimus dorsi", "inferior", "flexion";
    moving_deltoid_anterior_abduction: Rhythm, "deltoid", "anterior", "coronal-plane abduction";
    moving_deltoid_anterior_flexion: Rhythm, "deltoid", "anterior", "flexion";
    moving_deltoid_middle_abduction: Rhythm, "deltoid", "middle", "coronal-plane abduction";
    moving_deltoid_middle_flexion: Rhythm, "deltoid", "middle", "flexion";
    moving_deltoid_posterior_abduction: Rhythm, "deltoid", "posterior", "coronal-plane abduction";
    moving_deltoid_posterior_flexion: Rhythm, "deltoid", "posterior", "flexion";
    moving_supraspinatus_anterior_abduction: Rhythm, "supraspinatus", "anterior", "coronal-plane abduction";
    moving_supraspinatus_anterior_flexion: Rhythm, "supraspinatus", "anterior", "flexion";
    moving_supraspinatus_posterior_abduction: Rhythm, "supraspinatus", "posterior", "coronal-plane abduction";
    moving_supraspinatus_posterior_flexion: Rhythm, "supraspinatus", "posterior", "flexion";
    moving_infraspinatus_superior_abduction: Rhythm, "infraspinatus", "superior", "coronal-plane abduction";
    moving_infraspinatus_superior_flexion: Rhythm, "infraspinatus", "superior", "flexion";
    moving_infraspinatus_inferior_abduction: Rhythm, "infraspinatus", "inferior", "coronal-plane abduction";
    moving_infraspinatus_inferior_flexion: Rhythm, "infraspinatus", "inferior", "flexion";
    moving_subscapularis_superior_abduction: Rhythm, "subscapularis", "superior", "coronal-plane abduction";
    moving_subscapularis_superior_flexion: Rhythm, "subscapularis", "superior", "flexion";
    moving_subscapularis_middle_abduction: Rhythm, "subscapularis", "middle", "coronal-plane abduction";
    moving_subscapularis_middle_flexion: Rhythm, "subscapularis", "middle", "flexion";
    moving_subscapularis_inferior_abduction: Rhythm, "subscapularis", "inferior", "coronal-plane abduction";
    moving_subscapularis_inferior_flexion: Rhythm, "subscapularis", "inferior", "flexion";
    moving_teres_minor_abduction: Rhythm, "teres minor", "", "coronal-plane abduction";
    moving_teres_minor_flexion: Rhythm, "teres minor", "", "flexion";
    moving_teres_major_abduction: Rhythm, "teres major", "", "coronal-plane abduction";
    moving_teres_major_flexion: Rhythm, "teres major", "", "flexion";
    moving_pectoralis_major_superior_abduction: Rhythm, "pectoralis major", "superior", "coronal-plane abduction";
    moving_pectoralis_major_superior_flexion: Rhythm, "pectoralis major", "superior", "flexion";
    moving_pectoralis_major_middle_abduction: Rhythm, "pectoralis major", "middle", "coronal-plane abduction";
    moving_pectoralis_major_middle_flexion: Rhythm, "pectoralis major", "middle", "flexion";
    moving_pectoralis_major_inferior_abduction: Rhythm, "pectoralis major", "inferior", "coronal-plane abduction";
    moving_pectoralis_major_inferior_flexion: Rhythm, "pectoralis major", "inferior", "flexion";
    moving_latissimus_dorsi_middle_abduction: Rhythm, "latissimus dorsi", "middle", "coronal-plane abduction";
    moving_latissimus_dorsi_middle_flexion: Rhythm, "latissimus dorsi", "middle", "flexion";
    moving_latissimus_dorsi_inferior_abduction: Rhythm, "latissimus dorsi", "inferior", "coronal-plane abduction";
    moving_latissimus_dorsi_inferior_flexion: Rhythm, "latissimus dorsi", "inferior", "flexion";
}
