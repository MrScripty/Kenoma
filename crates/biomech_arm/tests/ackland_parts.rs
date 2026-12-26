//! Own-mesh stage 10: each of Ackland et al. (2008)'s thirty-four
//! comparisons of a muscle part's largest moment arm (`ackland2008`, its
//! table 1) as its own test, like for like with Ackland's rig and against
//! Ackland's own spread between specimens.
//!
//! `atlas_shoulder`'s two aggregate tests (`shoulder_moment_arms_compared_
//! with_ackland_2008`, fixed girdle; `girdle_moment_arms_compared_with_
//! ackland_2008`, moving girdle) pin two lists of the comparisons the model
//! disagrees with. Since own-mesh stage 9 both fail on a mix of losses and
//! gains, so a later change to any one comparison no longer shows; they are
//! kept unchanged. Here each comparison is one test, so that a change in
//! either direction shows by name.
//!
//! **Ackland's rig** (read in full on PMC2644775, 2026-12-02). Moment arms
//! are "the gradient of the plot of tendon excursion vs. joint angle", the
//! joint angles being "glenohumeral joint angles" from bone pins on the
//! humerus and the scapula. Each scapulohumeral part's suture ran over
//! pulleys "fixed to the rotary frame" that carried the potted scapula,
//! towards its origin's centroid, which "ensured the lines-of-action of
//! these muscles remained fixed relative to the scapula during rotation of
//! the rotary frame" (the deltoid's through eyelets at its origins, the
//! clavicle pinned). So for those twelve parts the scapula's turn (the
//! rig's rhythm) changes nothing: the like-for-like model is the humerus
//! turned against a still scapula by Ackland's glenohumeral angle, which is
//! the model with its girdle fixed, whose shoulder coordinates then turn
//! the humerus against the scapula alone. The aggregate moving-girdle test
//! takes the leverage about the shoulder coordinate, which with the girdle
//! moving measures the humerus against the trunk (`biomech_arm::girdle`),
//! at a humerus-to-trunk angle equal to Ackland's glenohumeral one: not
//! like for like (own-mesh stage 10's report, section 1). Since own-mesh
//! stage 11 it is an ignored diagnostic that prints its lists, for that
//! reason; the fixed-girdle aggregate and the tests here are the checks.
//!
//! Pectoralis major and latissimus dorsi arise on the trunk, and their
//! lines were not their specimens' own: "Lines-of-action were determined
//! using a computational model as described elsewhere (Garner & Pandy,
//! 2001)", through holes in Perspex plates positioned around the scapula,
//! one of fifteen for each part along the motion, and the Discussion names
//! it a limitation that they "were based on the anatomy of the Visual Human
//! Male ... and were not representative of specimen-specific anatomy".
//! Their comparisons are with tendon excursion on the specimens' humeri
//! along one man's modelled lines, read here like the others, with the
//! trunk at rest against the scapula (judged the nearest the model allows:
//! a reading with the girdle moved by the model's rhythm to the same
//! glenohumeral turn was tried and does not reproduce even the
//! scapulohumeral parts, whose lever must not depend on it, because the
//! model's rhythm tilts and protracts the scapula where Ackland's rig only
//! pivoted it; the middle deltoid at 95° reads 15.9 mm that way against
//! 27.0 mm with the scapula still). In every comparison the model's plane
//! of abduction is the trunk's coronal plane; Ackland's lay 30° behind the
//! scapular plane, and the atlas scapula is protracted 15.5° (judged near).
//!
//! **Ackland's spread.** "The standard deviation of each moment arm across
//! the eight specimens was computed and used as the measure of the
//! dispersion of results" (Data analysis), but table 1 prints means only
//! and figures 3 to 5 draw the means without bars. The text prints the SD
//! of six of the thirty-four largest moment arms (Results and Discussion):
//! the anterior and posterior supraspinatus in flexion, 41.8 ± 2.6 and
//! 43.5 ± 3.1 mm; the middle deltoid in flexion, 12.2 ± 3.2 mm; teres
//! major's "peak adduction and extensor moment arms of 46.1 ± 2.3 mm and
//! 54.4 ± 3.5 mm"; the superior pectoralis major in flexion, 53.7 ± 2.1
//! mm. Those six use their own SD; the other twenty-eight use the largest
//! SD Ackland prints, 3.5 mm (constructed: no band is wider than a spread
//! Ackland measured; the six lie between 2.1 and 3.5 mm whatever the size
//! of the moment arm). The SD of every comparison is a data request
//! (`data-requests.md` 1.OM10).
//!
//! **The band** is two SDs either side of Ackland's mean (constructed, the
//! convention of R54a's and own-mesh stage 9's measured site checks: a
//! model within it reads as one more specimen). Eight specimens, four men
//! and four women, 81 to 98 years, fresh-frozen; each moment arm scaled to
//! the specimens' mean head radius (not printed; the model's is not
//! scaled). The sexes are equal in number, so the mean weights them
//! equally.
//!
//! Each test's verdict on own-mesh stage 10's default is in its doc
//! comment: a pass, or an honest failure with its trace. Never widen a band
//! to make one pass.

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

/// Ackland's part and the model's line for it.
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
    (
        "pectoralis major",
        "superior",
        "pectoralis_major_clavicular",
    ),
    (
        "pectoralis major",
        "middle",
        "pectoralis_major_sternocostal",
    ),
    ("pectoralis major", "inferior", "pectoralis_major_abdominal"),
    ("latissimus dorsi", "middle", "latissimus_dorsi_middle"),
    ("latissimus dorsi", "inferior", "latissimus_dorsi_inferior"),
];

const MOTIONS: [(&str, &str); 2] = [
    ("coronal-plane abduction", "shoulder_abduction"),
    ("flexion", "shoulder_flexion"),
];

/// One comparison: Ackland's part and motion, the glenohumeral angle
/// (degrees), the measured mean and SD (metres), whether the SD is printed,
/// and the model's moment arm there (metres).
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

fn compare() -> Result<Vec<Comparison>, Box<dyn Error>> {
    let arm = Arm::assemble_with(
        common::variant::arm_definition()?,
        Tendon::Rigid,
        Girdle::Fixed,
    )?;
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
            out.push(Comparison {
                muscle,
                part,
                motion,
                angle,
                measured,
                sd: printed.unwrap_or(LARGEST_PRINTED_SD),
                printed: printed.is_some(),
                model: moment_arm(&arm, line, coordinate, &pose(&arm, &[(coordinate, angle)])?)?,
            });
        }
    }
    Ok(out)
}

/// The comparisons, found once for every test of this file.
fn comparisons() -> Result<&'static [Comparison], Box<dyn Error>> {
    static FOUND: OnceLock<Result<Vec<Comparison>, String>> = OnceLock::new();
    match FOUND.get_or_init(|| compare().map_err(|error| error.to_string())) {
        Ok(found) => Ok(found),
        Err(error) => Err(error.clone().into()),
    }
}

fn describe(c: &Comparison) -> String {
    format!(
        "{} {}, {}: model {:.1} mm against Ackland's {:.1} ± {:.1} mm ({}) at {}° \
         glenohumeral; z {:+.2}",
        c.muscle,
        c.part,
        c.motion,
        c.model * 1e3,
        c.measured * 1e3,
        c.sd * 1e3,
        if c.printed {
            "printed SD"
        } else {
            "the largest printed SD"
        },
        c.angle,
        (c.model - c.measured) / c.sd
    )
}

/// The model's moment arm for Ackland's `muscle` `part` in `motion` within
/// two of Ackland's SDs of the measured mean.
fn check(muscle: &str, part: &str, motion: &str) -> TestResult {
    let found = comparisons()?
        .iter()
        .find(|c| c.muscle == muscle && c.part == part && c.motion == motion)
        .ok_or_else(|| format!("no comparison {muscle} {part} {motion}"))?;
    println!("{}", describe(found));
    let z = (found.model - found.measured) / found.sd;
    assert!(z.abs() <= BAND_SD, "{}", describe(found));
    Ok(())
}

/// Every comparison, printed together (not a check: the tests below are).
#[test]
fn ackland_comparisons_listed() -> TestResult {
    for c in comparisons()? {
        println!("{}", describe(c));
    }
    Ok(())
}

macro_rules! comparison_tests {
    ($($(#[$meta:meta])* $test:ident: $muscle:literal, $part:literal, $motion:literal;)*) => {
        $(
            $(#[$meta])*
            #[test]
            fn $test() -> TestResult {
                check($muscle, $part, $motion)
            }
        )*
    };
}

comparison_tests! {
    /// Passes (OM10: 28.6 against 30.2 mm at 120°, z −0.44).
    deltoid_anterior_abduction: "deltoid", "anterior", "coronal-plane abduction";
    /// Fails, honestly (OM10: 22.1 against 40.0 mm at 120°, z −5.1). The
    /// line raises the arm forward the right way with about half the
    /// leverage (shoulder round 2 freed it from the humeral neck); Ackland
    /// names the anterior deltoid's moment arms "subject to error, as the
    /// clavicle was pinned in the anatomical position". Not traced further.
    deltoid_anterior_flexion: "deltoid", "anterior", "flexion";
    /// Passes (OM10: 26.8 against 29.1 mm at 86°, z −0.65).
    deltoid_middle_abduction: "deltoid", "middle", "coronal-plane abduction";
    /// Passes (OM10: 10.9 against 12.2 ± 3.2 mm at 120°, z −0.41).
    deltoid_middle_flexion: "deltoid", "middle", "flexion";
    /// Passes (OM10: −12.6 against −15.9 mm at 5°, z +0.94).
    deltoid_posterior_abduction: "deltoid", "posterior", "coronal-plane abduction";
    /// Passes (OM10: −38.6 against −33.0 mm at 30°, z −1.61).
    deltoid_posterior_flexion: "deltoid", "posterior", "flexion";
    /// Passes (OM10: 20.6 against 23.2 mm at 10°, z −0.75).
    supraspinatus_anterior_abduction: "supraspinatus", "anterior", "coronal-plane abduction";
    /// Fails, honestly (OM10: 9.8 against 41.8 ± 2.6 mm at 2.5°, z −12.3).
    /// The measured lever is nearly twice the head's radius (22.9 mm on the
    /// atlas); the model's tendon lies over the top of the head, as one
    /// line for both of Ackland's halves (shoulder round 3; `atlas_shoulder`'s
    /// `EXPECTED_FAR`).
    supraspinatus_anterior_flexion: "supraspinatus", "anterior", "flexion";
    /// Passes (OM10: 20.7 against 26.8 mm at 2.5°, z −1.76).
    supraspinatus_posterior_abduction: "supraspinatus", "posterior", "coronal-plane abduction";
    /// Fails, honestly (OM10: 9.8 against 43.5 ± 3.1 mm at 2.5°, z −10.9),
    /// as the anterior half.
    supraspinatus_posterior_flexion: "supraspinatus", "posterior", "flexion";
    /// Passes, near the band's edge (OM10: 6.6 against 13.4 mm at 28°,
    /// z −1.94).
    infraspinatus_superior_abduction: "infraspinatus", "superior", "coronal-plane abduction";
    /// Passes (OM10: 2.7 against 7.1 mm at 33°, z −1.25).
    infraspinatus_superior_flexion: "infraspinatus", "superior", "flexion";
    /// Passes (OM10: 8.5 against 10.9 mm at 75°, z −0.70).
    infraspinatus_inferior_abduction: "infraspinatus", "inferior", "coronal-plane abduction";
    /// Fails, honestly (OM10: +5.0 against −6.8 mm at 23°, z +3.4). On its
    /// measured footprint the inferior infraspinatus inserts behind the
    /// head's centre and its free line raises the arm forward, as teres
    /// minor's does (own-mesh stage 8, section 1.1; Ackland: "in flexion,
    /// the teres minor and inferior infraspinatus had mainly extensor
    /// moment arms"). Data request 1.OM8.
    infraspinatus_inferior_flexion: "infraspinatus", "inferior", "flexion";
    /// Fails, honestly (OM10: +0.5 against −9.5 mm at 94°, z +2.9). The
    /// upper part's measured origin and insertion (own-mesh stage 9) leave
    /// its line near the joint's centre in abduction. Not traced further.
    subscapularis_superior_abduction: "subscapularis", "superior", "coronal-plane abduction";
    /// Fails, honestly (OM10: −5.6 against +35.3 mm at 2.5°, z −11.7). The
    /// measured lever exceeds the head's radius, which no line lying on the
    /// head can have; on its measured origin the line passes below the
    /// centre (own-mesh stage 9, section 2.2). Data request 1.OM9.
    subscapularis_superior_flexion: "subscapularis", "superior", "flexion";
    /// Passes (OM10: −11.2 against −12.7 mm at 94°, z +0.43).
    subscapularis_middle_abduction: "subscapularis", "middle", "coronal-plane abduction";
    /// Fails, honestly (OM10: −13.3 against +24.2 mm at 2.5°, z −10.7): the
    /// line lies on the head and passes below its centre (shoulder round 3;
    /// `atlas_shoulder`'s `EXPECTED_WRONG_WAY`).
    subscapularis_middle_flexion: "subscapularis", "middle", "flexion";
    /// Passes (OM10: −19.5 against −16.6 mm at 90°, z −0.83).
    subscapularis_inferior_abduction: "subscapularis", "inferior", "coronal-plane abduction";
    /// Fails, honestly (OM10: −23.0 against +10.4 mm at 2.5°, z −9.5), as
    /// the middle part.
    subscapularis_inferior_flexion: "subscapularis", "inferior", "flexion";
    /// Passes (OM10: 3.6 against 5.1 mm at 120°, z −0.42).
    teres_minor_abduction: "teres minor", "", "coronal-plane abduction";
    /// Fails, honestly (OM10: +7.8 against −18.7 mm at 2.5°, z +7.6). The
    /// measured insertion lies behind the head's centre and every free line
    /// to the measured origin raises the arm forward; extension needs a
    /// tendon held below the centre, which nothing measured describes
    /// (own-mesh stage 8, section 1.1; data request 1.OM8).
    teres_minor_flexion: "teres minor", "", "flexion";
    /// Fails, honestly (OM10: −38.6 against −46.1 ± 2.3 mm at 83°, z +3.3):
    /// 7.5 mm short of a printed SD of 2.3 mm. Not traced; its ends are the
    /// deposit's (own-mesh stage 9).
    teres_major_abduction: "teres major", "", "coronal-plane abduction";
    /// Fails, honestly (OM10: −46.2 against −54.4 ± 3.5 mm at 56°, z +2.3),
    /// as in abduction.
    teres_major_flexion: "teres major", "", "flexion";
    /// Fails, honestly (OM10: 36.0 against 11.2 mm at 120°, z +7.1; 32.3
    /// with the one atlas origin). The clavicular part's lines from the
    /// deposit's clavicle origins pass well above the joint at 120°; Ackland's
    /// line was Garner and Pandy's modelled one, not the specimens'. Data
    /// request 1.OM10.
    pectoralis_major_superior_abduction: "pectoralis major", "superior", "coronal-plane abduction";
    /// Fails, honestly (OM10: 19.9 against 53.7 ± 2.1 mm at 71°, z −16.1;
    /// 15.9 with the one atlas origin), as in abduction: a modelled line in
    /// the rig against the measured origins here.
    pectoralis_major_superior_flexion: "pectoralis major", "superior", "flexion";
    /// Fails, honestly (OM10: −51.1 against −32.9 mm at 41°, z −5.2; −54.0
    /// with the one atlas origin). Own-mesh stage 9 judged the one-point
    /// origin the cause; the measured fan brings 2.9 mm of the 21. What is
    /// left lies with the insertion 84.6 mm down the shaft (the deposit's,
    /// which passes its own check) against a line Ackland's rig took from
    /// one man's model. Data request 1.OM10.
    pectoralis_major_middle_abduction: "pectoralis major", "middle", "coronal-plane abduction";
    /// Fails, honestly (OM10: 8.3 against 15.9 mm at 45°, z −2.2; 7.6 with
    /// the one atlas origin), as in abduction.
    pectoralis_major_middle_flexion: "pectoralis major", "middle", "flexion";
    /// Passes since OM10 (−38.2 against −33.6 mm at 64°, z −1.30): the
    /// deposit's lower costal origins lie about 70 mm higher than the atlas's one
    /// origin, which gave −44.0 (z −2.98, failing).
    pectoralis_major_inferior_abduction: "pectoralis major", "inferior", "coronal-plane abduction";
    /// Fails, honestly (OM10: −48.1 against −9.3 mm at 98°, z −11.1; −50.9
    /// with the one atlas origin). The lines from the lower chest stand off
    /// the still shoulder blade as the arm rises; Ackland's were modelled.
    pectoralis_major_inferior_flexion: "pectoralis major", "inferior", "flexion";
    /// Passes (−35.9 against −38.6 mm at 64°, z +0.78; −36.5 before the line
    /// lay on the chest, issue I23).
    latissimus_dorsi_middle_abduction: "latissimus dorsi", "middle", "coronal-plane abduction";
    /// Fails, honestly (−38.4 against −7.8 mm at 30°, z −8.7; −39.1 before
    /// the line lay on the chest, issue I23, so where it starts is not the
    /// cause). The tendon ends beside teres major's, 36 to 48 mm below the
    /// joint, and both pull backwards. For teres major, along a line of the
    /// specimen's own scapula, Ackland measured 54 mm of extension; for this
    /// muscle, along a line modelled on one man, 8. The two cannot differ so
    /// much. Ackland's later review (`hik2019`, abstract) gives both muscles
    /// prominent leverage in extension. Data request 1.OM10.
    latissimus_dorsi_middle_flexion: "latissimus dorsi", "middle", "flexion";
    /// Passes (−36.0 against −38.1 mm at 71°, z +0.60).
    latissimus_dorsi_inferior_abduction: "latissimus dorsi", "inferior", "coronal-plane abduction";
    /// Fails, honestly (−38.5 against −10.8 mm at 53°, z −7.9), as the
    /// middle bundle.
    latissimus_dorsi_inferior_flexion: "latissimus dorsi", "inferior", "flexion";
}
