//! Carpus round 5: flexor carpi ulnaris (FCU) against the measurements R30a
//! found like for like (reports/r30a-wrist-ulnar.md, section 5, items 3 and
//! 5), on the committed carpal seat (joint round 20's, adopted in this
//! round) or on the one `KENOMA_VARIANT` names (`carpus-jr15`, the seat
//! before). The like-for-like `delp1996` strength tests are in
//! `atlas_forearm.rs`.
//!
//! - FCU's deviation moment arm against the wrist's angle, beside
//!   `loren1996`'s fitted curve in the neutral forearm (tendon excursion, 5
//!   fresh cadaver arms, elbow 90°), and its mean over the model's sweep
//!   against R30a's pooled tendon-excursion value (`garland2018` and
//!   `loren1996`).
//! - FCU's sarcomere length at full wrist flexion against `lieber2002`'s
//!   intraoperative laser diffraction in 12 patients.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use common::{measurements, moment_arm, norm_fibre_length, number, pose, TestResult};

/// The two heads of FCU in the model.
const HEADS: [&str; 2] = ["flexor_carpi_ulnaris", "flexor_carpi_ulnaris_ulnar"];

/// The model's deviation sweep for tendon-excursion means
/// (`atlas_forearm.rs`, `DEVIATION_SWEEP`): 15° radial to 25° ulnar.
const DEVIATION_SWEEP: [f64; 9] = [-15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0];

/// `loren1996`'s fitted FCU deviation moment arm (mm, ulnar positive) at
/// `x` degrees of ulnar deviation, in its three forearm rotations
/// (appendix; read in full by R30a): pronated, neutral, supinated.
fn loren_fcu(x: f64) -> [f64; 3] {
    [
        19.0 - 9.4e-4 * x.powi(3),
        23.0 - 0.24 * x - 4.0e-6 * x.powi(5),
        22.0 - 0.45 * x,
    ]
}

/// The spread of `loren1996`'s FCU deviation lever: its peak's SE (2.1 mm)
/// times √5 (R30a section 1.1; judged, since the appendix prints the fits
/// without a spread at each angle).
const LOREN_SD_MM: f64 = 4.7;

/// R30a's pooled FCU deviation lever over the sweep (derived, section 1.1):
/// `garland2018` 11.7 mm (n 10) and `loren1996`'s neutral fit averaged over
/// the sweep, 16.0 mm (n 5), weighted by specimens; total SD over every
/// specimen.
const POOLED_SWEEP_MM: (f64, f64) = (13.15, 4.70);

#[test]
fn fcu_deviation_lever_compared_with_loren_1996_in_the_neutral_forearm() -> TestResult {
    // The model's FCU lever, the two heads weighted by peak force, elbow at
    // 90° as in loren1996, forearm neutral (thumb up; loren1996 names it
    // neutral without an angle). The like-for-like checks (R30a section 5,
    // item 3): at the neutral wrist and at 20° of ulnar deviation against
    // Loren's neutral fit, and the mean over the sweep against the pooled
    // value. The window is the one `wrist_moment_arms_compared_with_
    // measurements` holds Garland's twelve levers to: two standard
    // deviations. Loren's pronated and supinated curves are printed beside
    // the model at ±60° (its rotation angles are not stated; judged).
    let arm = common::variant::arm(Tendon::Rigid)?;
    let mut forces = Vec::new();
    for head in HEADS {
        let index = arm.muscle(head).ok_or("no FCU head")?;
        forces.push((
            head,
            arm.model.muscles()[index].parameters.max_isometric_force,
        ));
    }
    let total: f64 = forces.iter().map(|(_, force)| force).sum();
    let lever = |pronation: f64, deviation: f64| -> Result<f64, Box<dyn Error>> {
        let q = pose(
            &arm,
            &[
                ("elbow_flexion", 90.0),
                ("forearm_pronation", pronation),
                ("wrist_deviation", deviation),
            ],
        )?;
        let mut sum = 0.0;
        for (head, force) in &forces {
            sum += force * moment_arm(&arm, head, "wrist_deviation", &q)?;
        }
        Ok(sum / total * 1e3)
    };
    println!(
        "ulnar deviation | model pronated 60°, neutral, supinated 60° | loren1996 pronated, \
         neutral, supinated (mm)"
    );
    for deviation in [-15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0] {
        let loren = loren_fcu(deviation);
        println!(
            "{deviation:+.0}° | {:.1}, {:.1}, {:.1} | {:.1}, {:.1}, {:.1}",
            lever(60.0, deviation)?,
            lever(0.0, deviation)?,
            lever(-60.0, deviation)?,
            loren[0],
            loren[1],
            loren[2]
        );
    }
    let mut far = Vec::new();
    for deviation in [0.0, 20.0] {
        let (model, measured) = (lever(0.0, deviation)?, loren_fcu(deviation)[1]);
        let z = (model - measured) / LOREN_SD_MM;
        println!(
            "at {deviation:.0}° ulnar, neutral forearm: model {model:.1} mm | loren1996 \
             {measured:.1} ({LOREN_SD_MM}, judged) | {z:+.2} SD"
        );
        if z.abs() > 2.0 {
            far.push((deviation, z));
        }
    }
    let mut sum = 0.0;
    for deviation in DEVIATION_SWEEP {
        sum += lever(0.0, deviation)?;
    }
    let mean = sum / DEVIATION_SWEEP.len() as f64;
    let (pooled, sd) = POOLED_SWEEP_MM;
    let z = (mean - pooled) / sd;
    println!(
        "mean over 15° radial to 25° ulnar: model {mean:.2} mm | pooled {pooled} ({sd}) | {z:+.2} SD"
    );
    if z.abs() > 2.0 {
        far.push((f64::NAN, z));
    }
    assert!(far.is_empty(), "beyond two SD: {far:?}");
    Ok(())
}

#[test]
fn fcu_sarcomere_length_at_full_wrist_flexion_compared_with_lieber_2002() -> TestResult {
    // Lieber & Fridén (2002): the normally innervated FCU of 12 patients
    // with radial nerve palsy, sarcomere length by intraoperative laser
    // diffraction 5 cm proximal to the wrist crease, elbow about 20°
    // flexed, wrist fully flexed: 2.41 µm, SE 0.31, so SD 1.07 (derived,
    // SE × √12). Like for like (R30a section 1.4): FCU has no elbow lever
    // (`friden2004`), and its levers change little with forearm rotation
    // (`loren1996`), whose angle the paper does not state; the model's
    // forearm is put in neutral (judged). The model's sarcomere length is
    // its fibre length over its optimal length times 2.7 µm (the fibre-
    // length tables' normalisation), with the two heads weighted by peak
    // force (judged; Lieber sampled one bundle), at the model's full
    // flexion. Within one standard deviation.
    let arm = common::variant::arm(Tendon::Rigid)?;
    let table = measurements("h_sarcomere_lengths_in_situ.csv")?;
    let found = table
        .iter()
        .find(|row| {
            row.get("source_id").map(String::as_str) == Some("lieber2002")
                && row
                    .get("quantity")
                    .is_some_and(|q| q.starts_with("FCU sarcomere length, wrist fully FLEXED"))
        })
        .ok_or("no lieber2002 row")?;
    // The spread is printed as "SEM 0.31" (µm).
    let se: f64 = found
        .get("spread_printed")
        .and_then(|text| text.strip_prefix("SEM "))
        .ok_or("lieber2002's spread is not an SEM")?
        .parse()?;
    let (mean, n) = (number(found, "value_printed")?, number(found, "n")?);
    let sd = se * n.sqrt();
    let index = arm.coordinate("wrist_flexion").ok_or("no wrist flexion")?;
    let full_flexion = arm.coordinates[index].range[1].to_degrees();
    let q = pose(
        &arm,
        &[
            ("elbow_flexion", 20.0),
            ("forearm_pronation", 0.0),
            ("wrist_flexion", full_flexion),
        ],
    )?;
    let (mut weighted, mut total) = (0.0, 0.0);
    for head in HEADS {
        let muscle = arm.muscle(head).ok_or("no FCU head")?;
        let force = arm.model.muscles()[muscle].parameters.max_isometric_force;
        let length = 2.7 * norm_fibre_length(&arm, head, &q)?;
        println!("{head} at {full_flexion:.0}° of flexion: {length:.2} µm");
        weighted += force * length;
        total += force;
    }
    let model = weighted / total;
    let z = (model - mean) / sd;
    println!(
        "FCU at full flexion: model {model:.2} µm ({:.2} of optimal) | lieber2002 {mean} (SD \
         {sd:.2}) | {z:+.2} SD",
        model / 2.7
    );
    assert!(z.abs() < 1.0, "{model:.2} µm, {z:+.2} SD");
    Ok(())
}
