//! The forearm, wrist and hand muscles of the arm built from the anatomy
//! atlas, compared with anatomy and with published measurements of moment
//! arms, strength and fibre length.
//!
//! The hand is one rigid body in this model, so the muscles of the fingers
//! and thumb act on the wrist only.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::collections::HashMap;
use std::error::Error;

use biomech::geometry::obj::parse_obj;
use biomech::model::Tendon;
use biomech_arm::strength::{Protocol, SeoGrip};
use biomech_arm::Arm;
use common::{
    mean_moment_arm, measurements, moment_arm, norm_fibre_length, number, pose, row, scaled_atlas,
    strength_as, TestResult,
};
use nalgebra::DVector;

/// The posture the wrist and forearm are examined in unless stated: elbow
/// at a right angle, forearm in neutral rotation (thumb up), wrist straight.
const NEUTRAL: &[(&str, f64)] = &[("elbow_flexion", 90.0)];

/// Wrist angles (degrees) over which a moment arm is averaged for
/// comparison with a moment arm measured as tendon travel over a range of
/// passive motion: the middle of the model's ranges.
const FLEXION_SWEEP: [f64; 11] = [
    -50.0, -40.0, -30.0, -20.0, -10.0, 0.0, 10.0, 20.0, 30.0, 40.0, 50.0,
];
const DEVIATION_SWEEP: [f64; 9] = [-15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0];

/// Every pose on a grid of `steps + 1` values of each of the named
/// coordinates over its range, the others at zero.
fn grid(arm: &Arm, coordinates: &[usize], steps: usize) -> Vec<DVector<f64>> {
    let mut poses = vec![DVector::zeros(arm.coordinates.len())];
    for &coordinate in coordinates {
        let [low, high] = arm.coordinates[coordinate].range;
        poses = poses
            .iter()
            .flat_map(|pose| {
                (0..=steps).map(move |step| {
                    let mut next = pose.clone();
                    next[coordinate] = low + (high - low) * step as f64 / steps as f64;
                    next
                })
            })
            .collect();
    }
    poses
}

/// The coordinates of the joints between the most proximal and the most
/// distal body a muscle's path touches.
fn crossed(arm: &Arm, muscle: usize) -> Vec<usize> {
    let definition = &arm.definition.muscles[muscle];
    let rank = |body: &str| arm.definition.bodies.iter().position(|b| b.name == body);
    let ranks: Vec<usize> = definition
        .points
        .iter()
        .map(|point| point.body.as_str())
        .chain(definition.wraps.iter().map(|wrap| wrap.body.as_str()))
        .filter_map(rank)
        .collect();
    let (Some(&low), Some(&high)) = (ranks.iter().min(), ranks.iter().max()) else {
        return Vec::new();
    };
    arm.definition
        .bodies
        .iter()
        .enumerate()
        .filter(|(index, _)| *index > low && *index <= high)
        .flat_map(|(_, body)| body.joints.iter())
        .filter_map(|joint| arm.coordinate(&joint.coordinate))
        .collect()
}

#[test]
fn forearm_and_wrist_muscles_act_as_anatomy_says() -> TestResult {
    let arm = common::variant::arm(Tendon::Rigid)?;
    let neutral = pose(&arm, NEUTRAL)?;
    // The sign of each muscle's moment arm in the neutral posture: +1 flexes
    // the wrist, turns the hand towards the little finger, or pronates the
    // forearm; 0 where anatomy gives the muscle no clear action about that
    // axis, or where the model's sign is discussed below.
    #[rustfmt::skip]
    let actions: [(&str, i8, i8, i8); 25] = [
        // muscle, wrist flexion, ulnar deviation, pronation
        ("extensor_carpi_radialis_longus", -1, -1, 0),
        ("extensor_carpi_radialis_brevis", -1, -1, 0),
        ("extensor_carpi_ulnaris", 0, 1, 0),
        ("extensor_carpi_ulnaris_ulnar", 0, 1, 0),
        ("flexor_carpi_radialis", 1, -1, 0),
        ("flexor_carpi_ulnaris", 1, 1, 0),
        ("flexor_carpi_ulnaris_ulnar", 1, 1, 0),
        ("palmaris_longus", 1, 0, 0),
        ("flexor_digitorum_superficialis", 1, 0, 0),
        ("flexor_digitorum_superficialis_radial", 1, 0, 0),
        ("flexor_digitorum_profundus", 1, 0, 0),
        ("flexor_pollicis_longus", 1, -1, 0),
        ("extensor_digitorum", -1, 0, 0),
        ("extensor_digiti_minimi", -1, 1, 0),
        ("extensor_indicis", -1, 0, 0),
        ("extensor_pollicis_longus", -1, -1, 0),
        ("extensor_pollicis_brevis", 0, -1, 0),
        ("abductor_pollicis_longus", 0, -1, 0),
        ("pronator_teres", 0, 0, 1),
        ("pronator_teres_ulnar", 0, 0, 1),
        ("pronator_quadratus", 0, 0, 1),
        ("supinator", 0, 0, -1),
        ("biceps_long", 0, 0, -1),
        ("biceps_short", 0, 0, -1),
        ("brachioradialis", 0, 0, 0),
    ];
    for (muscle, flexion, deviation, pronation) in actions {
        for (coordinate, wanted) in [
            ("wrist_flexion", flexion),
            ("wrist_deviation", deviation),
            ("forearm_pronation", pronation),
        ] {
            let found = moment_arm(&arm, muscle, coordinate, &neutral)?;
            if wanted != 0 {
                assert!(
                    found * f64::from(wanted) > 0.001,
                    "{muscle}: moment arm about {coordinate} is {:.1} mm",
                    found * 1e3
                );
            }
        }
    }
    // The pronators pronate and the supinators supinate wherever the forearm
    // is, and the biceps supinates more strongly the further it is pronated.
    for degrees in [-60.0, -30.0, 0.0, 30.0, 60.0] {
        let q = pose(
            &arm,
            &[("elbow_flexion", 90.0), ("forearm_pronation", degrees)],
        )?;
        for (muscle, sign) in [
            ("pronator_teres", 1.0),
            ("pronator_teres_ulnar", 1.0),
            ("pronator_quadratus", 1.0),
            ("supinator", -1.0),
            ("biceps_long", -1.0),
            ("biceps_short", -1.0),
        ] {
            let found = moment_arm(&arm, muscle, "forearm_pronation", &q)?;
            assert!(
                found * sign > 0.001,
                "{muscle} at {degrees}°: {:.1} mm",
                found * 1e3
            );
        }
    }
    // Brachioradialis turns the forearm towards neutral from either side.
    for (degrees, sign) in [(-60.0, 1.0), (60.0, -1.0)] {
        let q = pose(
            &arm,
            &[("elbow_flexion", 90.0), ("forearm_pronation", degrees)],
        )?;
        assert!(moment_arm(&arm, "brachioradialis", "forearm_pronation", &q)? * sign > 0.003);
    }
    // The wrist's flexors stay flexors and its extensors extensors over the
    // whole range of flexion; anconeus extends the elbow at every angle.
    for degrees in [-75.0, -50.0, -25.0, 0.0, 25.0, 50.0, 75.0] {
        let q = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", degrees)])?;
        for (muscle, flexion, _, _) in actions {
            if flexion != 0 {
                let found = moment_arm(&arm, muscle, "wrist_flexion", &q)?;
                assert!(
                    found * f64::from(flexion) > 0.001,
                    "{muscle} at {degrees}° of wrist flexion: {:.1} mm",
                    found * 1e3
                );
            }
        }
    }
    for degrees in [0.0, 30.0, 60.0, 90.0, 120.0, 140.0] {
        let q = pose(&arm, &[("elbow_flexion", degrees)])?;
        let found = moment_arm(&arm, "anconeus", "elbow_flexion", &q)?;
        assert!(
            (-0.018..=-0.009).contains(&found),
            "anconeus at {degrees}°: {:.1} mm",
            found * 1e3
        );
    }
    Ok(())
}

/// A muscle's elbow flexion moment arm straight and at a right angle (m).
type ElbowLevers = (&'static str, f64, f64);

/// The elbow flexion moment arms of three forearm extensors, straight and at
/// a right angle, with the forearm in neutral rotation (positive flexes).
fn three_extensors_elbow_levers(arm: &Arm) -> Result<Vec<ElbowLevers>, Box<dyn Error>> {
    let straight = pose(arm, &[("elbow_flexion", 0.0)])?;
    let bent = pose(arm, &[("elbow_flexion", 90.0)])?;
    let mut levers = Vec::new();
    for muscle in [
        "extensor_carpi_radialis_brevis",
        "extensor_carpi_ulnaris",
        "extensor_digitorum",
    ] {
        let extended = moment_arm(arm, muscle, "elbow_flexion", &straight)?;
        let flexed = moment_arm(arm, muscle, "elbow_flexion", &bent)?;
        println!(
            "{muscle}: elbow flexion moment arm {:.2} mm straight, {:.2} mm at 90°",
            extended * 1e3,
            flexed * 1e3
        );
        levers.push((muscle, extended, flexed));
    }
    Ok(levers)
}

#[test]
fn three_forearm_extensors_elbow_levers_are_the_models_own() -> TestResult {
    // A regression pin on the model's own levers, not a measurement.
    // Until own-mesh stage 4b the three straightened the elbow near full
    // extension and bent it at a right angle (90°: ECRB 15.8, ECU 4.2, ED
    // 6.6 mm; ECU 3.9 until carpus round 3, 4.0 until joint round 15, 3.9
    // until carpus round 4; ED 6.7 until joint round 15), a deviation the
    // build report stated. Stage 4b put their origins on `bernholt2020`'s
    // footprints, in front of and below the lateral epicondyle; at 90° all
    // three now extend the elbow, and ECRB flexes it near straight. Split
    // from the comparison with Gray below and re-pinned in quotes lane Q2
    // (2026-11-30). Re-pinned in elbow round E2 (2026-11-30): ECRB's line
    // now arises at the proximal point of its measured footprint and bends
    // the elbow at both angles (4.86 and −5.33 mm before).
    let arm = common::variant::arm(Tendon::Rigid)?;
    let levers = three_extensors_elbow_levers(&arm)?;
    for ((muscle, extended, flexed), (straight_mm, right_angle_mm)) in
        levers
            .iter()
            .zip([(0.72, 4.92), (-2.91, -4.70), (-2.71, -0.97)])
    {
        assert!(
            (extended * 1e3 - straight_mm).abs() < 0.05,
            "{muscle} straight: {:.2} mm",
            extended * 1e3
        );
        assert!(
            (flexed * 1e3 - right_angle_mm).abs() < 0.05,
            "{muscle} at 90°: {:.2} mm",
            flexed * 1e3
        );
    }
    Ok(())
}

#[test]
fn extensor_digitorum_assists_elbow_extension_as_gray_says() -> TestResult {
    // Gray 1918's muscle-by-muscle Actions (p. 456) give extensor digitorum
    // an extending action at the elbow ("and finally the elbow"): a
    // source's statement, so this check is not re-pinned. It is asked
    // straight and at 90° (quotes lane Q2, 2026-11-30). Gray gives extensor
    // carpi radialis brevis no elbow action (p. 456), so elbow round E2
    // (2026-11-30; research lane R50a section 4.2) took it out of this
    // check, which was `three_forearm_extensors_assist_…`; the p. 323
    // sentence the check used to cite groups "the Extensors of the wrist",
    // ECRL among them, whom Gray (p. 456) and every measurement make an
    // elbow flexor. Gray (p. 456) also has extensor carpi ulnaris extend
    // the elbow ("by its continued action it extends the elbow-joint"), but
    // the only direct measurement, `ettema1998`'s strings in three embalmed
    // arms, bent the elbow with it in all three at every angle measured
    // (60 to 110°), so elbow round E3 (2026-11-30) took ECU out of this
    // check too (the check was `ecu_and_extensor_digitorum_assist_…`): a
    // textbook's statement does not stand against a measurement. ECU is
    // compared with Ettema like for like in
    // `the_ecu_line_turns_the_elbow_as_ettemas_three_arms_do`, and ECRB in
    // `the_ecrb_line_turns_the_elbow_as_ettemas_three_arms_do`. Ettema did
    // not measure extensor digitorum, so Gray's statement is still the
    // check for it.
    let arm = common::variant::arm(Tendon::Rigid)?;
    let named = ["extensor_digitorum"];
    for (muscle, extended, flexed) in three_extensors_elbow_levers(&arm)?
        .into_iter()
        .filter(|lever| named.contains(&lever.0))
    {
        assert!(
            extended < 0.0,
            "{muscle} straight: {:.1} mm",
            extended * 1e3
        );
        assert!(flexed < 0.0, "{muscle} at 90°: {:.1} mm", flexed * 1e3);
    }
    Ok(())
}

/// The angles (degrees of elbow flexion) at which `ettema1998`'s Table 2
/// prints its moment arms: the included angles 120, 95 and 70.
const ETTEMA_FLEXIONS: [f64; 3] = [60.0, 85.0, 110.0];

/// The range (low, high; m) of `ettema1998`'s elbow moment arms at each of
/// `flexions` (degrees of flexion) over the three arms and every segment
/// named in `abbreviations` (Table 2's abbreviations; three values per
/// segment). Table 2 prints the included angle, 180 less the flexion, read
/// as the staged body's test in `tissue_muscles.rs` reads it.
fn ettema_elbow_ranges(
    abbreviations: &[&str],
    flexions: &[f64],
) -> Result<Vec<(f64, f64)>, Box<dyn Error>> {
    let table = measurements("a_ettema1998_table2_elbow_forearm_moment_arms.csv")?;
    let mut ranges = Vec::new();
    for flexion in flexions {
        let printed = 180.0 - flexion;
        let values: Vec<f64> = table
            .iter()
            .filter(|row| {
                row.get("abbreviation")
                    .is_some_and(|name| abbreviations.contains(&name.as_str()))
                    && row.get("motion").map(String::as_str) == Some("elbow flexion-extension")
                    && row
                        .get("joint_angle_orig")
                        .and_then(|a| a.parse::<f64>().ok())
                        == Some(printed)
            })
            .map(|row| number(row, "moment_arm_m"))
            .collect::<Result<_, _>>()?;
        if values.len() != 3 * abbreviations.len() {
            return Err(format!(
                "three arms of {abbreviations:?} at {printed} degrees: {values:?}"
            )
            .into());
        }
        ranges.push(
            values
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| {
                    (low.min(*v), high.max(*v))
                }),
        );
    }
    Ok(ranges)
}

/// Elbow round E2: ECRB's line turns the elbow as three cadaver arms did,
/// by the criterion of the staged body's test
/// (`tissue_muscles::the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do`).
/// `ettema1998` (Table 2; three embalmed arms, sex and age not reported)
/// replaced each muscle by a string from origin to insertion and took the
/// moment arm as the slope of its length against the elbow angle, like for
/// like with a line model's: flexion, within the three arms' range, at 60,
/// 85 and 110 degrees of flexion (0.7 to 13.9, 1.3 to 17.0 and 3.4 to 19.7
/// mm). Ettema's fit spans the forearm from 30° of supination to 30° of
/// pronation about mid-prone (a truncated fit, the forearm's effect
/// averaged) with the hand plated at neutral, so the model is asked both at
/// mid-prone (0°) and as the mean over −30°, 0° and +30°, the wrist
/// straight and the other joints at zero. From own-mesh stage 4b the line
/// arose at the midpoint of `bernholt2020`'s footprint and straightened the
/// elbow here (−2.2, about −4.9 and −6.6 mm at mid-prone); E2 moved it to
/// the footprint's proximal point, the staged body's (research lane R50a;
/// the lead's decision).
#[test]
fn the_ecrb_line_turns_the_elbow_as_ettemas_three_arms_do() -> TestResult {
    line_turns_the_elbow_as_ettemas_arms("extensor_carpi_radialis_brevis", &["ECRB"])
}

/// Elbow round E3: `muscle`'s line against `ettema1998`'s strings for the
/// segments `abbreviations`, by the criterion of the ECRB line test above
/// (elbow round E2): at 60, 85 and 110° of flexion, both mid-prone and as
/// the mean over −30°, 0° and +30° of forearm rotation (Ettema's truncated
/// fit), the wrist straight and the other joints at zero, the lever must
/// lie within the range of Ettema's three arms. Prints every value and
/// fails on every one outside.
fn line_turns_the_elbow_as_ettemas_arms(muscle: &str, abbreviations: &[&str]) -> TestResult {
    let arm = common::variant::arm(Tendon::Rigid)?;
    let ranges = ettema_elbow_ranges(abbreviations, &ETTEMA_FLEXIONS)?;
    let mut failures = Vec::new();
    for (flexion, (low, high)) in ETTEMA_FLEXIONS.iter().zip(&ranges) {
        let at = |pronation: f64| -> Result<f64, Box<dyn Error>> {
            let q = pose(
                &arm,
                &[
                    ("elbow_flexion", *flexion),
                    ("forearm_pronation", pronation),
                ],
            )?;
            moment_arm(&arm, muscle, "elbow_flexion", &q)
        };
        let mid_prone = at(0.0)?;
        let mean = (at(-30.0)? + mid_prone + at(30.0)?) / 3.0;
        println!(
            "{muscle} line at {flexion:.0}°: {:+.2} mm mid-prone, {:+.2} mm over ±30° of \
             forearm rotation; Ettema's {abbreviations:?} {:.1} to {:.1} mm",
            mid_prone * 1e3,
            mean * 1e3,
            low * 1e3,
            high * 1e3
        );
        for (what, lever) in [("mid-prone", mid_prone), ("over ±30°", mean)] {
            if !(*low..=*high).contains(&lever) {
                failures.push(format!(
                    "{flexion:.0}° {what}: {:+.1} mm outside {:.1} to {:.1} mm",
                    lever * 1e3,
                    low * 1e3,
                    high * 1e3
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{muscle}: {}", failures.join("; "));
    Ok(())
}

/// Elbow round E3: extensor carpi ulnaris's line against `ettema1998`'s
/// three arms (1.3 to 4.4, 4.2 to 14.4 and 3.2 to 15.9 mm of flexion at
/// 60, 85 and 110°), by the ECRB line test's criterion. All three arms
/// bent the elbow with ECU at every angle; Gray (p. 456) has it extend the
/// elbow, and the model's line, from the midpoint of `bernholt2020`'s ECU
/// footprint (10 men; 8.5 to 13.8 mm below the lateral epicondyle, all of
/// it below the model's flexion axis), extends it (−5.5, −5.0 and −3.4 mm
/// mid-prone). Every point of that footprint gives an extending string
/// (−1.9 to −8.9 mm; E3's `tools/research/e3/strings.py`, derived); a
/// string fitted to Ettema's arms starts 4 to 13 mm above the axis, beside
/// their ECRB strings (derived). So this fails on a disagreement between
/// two measurements of where ECU arises, not on a modelling fault, and
/// the origin was not moved (report `elbow-e3.md`).
#[test]
fn the_ecu_line_turns_the_elbow_as_ettemas_three_arms_do() -> TestResult {
    line_turns_the_elbow_as_ettemas_arms("extensor_carpi_ulnaris", &["ECU"])
}

/// Elbow round E4: the supinator's humeral part, staged (`spec.toml`,
/// `supinator_humeral`; variant `supinator-humeral`), against `ettema1998`'s
/// string from the supinator's most proximal (humeral) fibre bundle, S-p,
/// by the E2/E3 criterion above. Not wholly like for like: Ettema's string
/// starts at the part's most proximal bundle, at a place the paper does not
/// give, and the model's line at the radial collateral ligament's measured
/// centre (`bernholt2020`), where `calixto2015` has the superficial
/// supinator arise; so this records how the line compares, and is not the
/// part's validation. Run with `KENOMA_VARIANT=supinator-humeral` after
/// `cargo run -p arm_builder -- --variants`.
#[test]
#[ignore = "staged: reads the variant supinator-humeral"]
fn the_supinators_humeral_line_turns_the_elbow_as_ettemas_three_arms_do() -> TestResult {
    line_turns_the_elbow_as_ettemas_arms("supinator_humeral", &["S-p"])
}

/// Elbow round E4: the supinator's humeral part, staged, turns the forearm
/// as `ettema1998`'s three strings from its humeral bundle (S-p) did: with
/// the elbow at 90° (Ettema's mid-range; the forearm test above holds the
/// whole supinator so), the forearm at 30° of pronation, mid-prone and 30°
/// of supination, its supination lever within the three arms' range (no
/// widening), the wrist straight and the other joints at zero. Like for
/// like on the forearm's axis, which the origin's place along the
/// epicondyle hardly moves. This is the validation that would make the part
/// default, with its elbow lever (the test above). Run with
/// `KENOMA_VARIANT=supinator-humeral`.
#[test]
#[ignore = "staged: reads the variant supinator-humeral"]
fn the_supinators_humeral_line_turns_the_forearm_as_ettemas_three_arms_do() -> TestResult {
    let arm = common::variant::arm(Tendon::Rigid)?;
    let table = measurements("a_ettema1998_table2_elbow_forearm_moment_arms.csv")?;
    let mut failures = Vec::new();
    for pronation in [30.0, 0.0, -30.0] {
        let values: Vec<f64> = table
            .iter()
            .filter(|row| {
                row.get("abbreviation").map(String::as_str) == Some("S-p")
                    && row.get("motion").map(String::as_str) == Some("forearm pronation-supination")
                    && row
                        .get("joint_angle_orig")
                        .and_then(|a| a.parse::<f64>().ok())
                        == Some(-pronation)
            })
            .map(|row| number(row, "moment_arm_m"))
            .collect::<Result<_, _>>()?;
        if values.len() != 3 {
            return Err(format!("three arms of S-p at {pronation}°: {values:?}").into());
        }
        let (low, high) = values
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                (a.min(*v), b.max(*v))
            });
        let q = pose(
            &arm,
            &[("elbow_flexion", 90.0), ("forearm_pronation", pronation)],
        )?;
        let model = moment_arm(&arm, "supinator_humeral", "forearm_pronation", &q)?;
        let whole = moment_arm(&arm, "supinator", "forearm_pronation", &q)?;
        println!(
            "pronation {pronation:+.0}°: humeral line {:.1} mm (ulnar line {:.1}) | S-p {:.1} to \
             {:.1} mm",
            model * 1e3,
            whole * 1e3,
            low * 1e3,
            high * 1e3
        );
        if !(low..=high).contains(&model) {
            failures.push(format!(
                "at {pronation:+.0}°: {:.1} mm, the arms {:.1} to {:.1}",
                model * 1e3,
                low * 1e3,
                high * 1e3
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    Ok(())
}

/// Elbow round E3: extensor carpi radialis longus's line (origin at the
/// midpoint of `bernholt2020`'s footprint, own-mesh stage 4b) against
/// `ettema1998`'s three arms (14.1 to 26.9, 20.4 to 35.7 and 23.6 to 51.1
/// mm), by the ECRB line test's criterion.
#[test]
fn the_ecrl_line_turns_the_elbow_as_ettemas_three_arms_do() -> TestResult {
    line_turns_the_elbow_as_ettemas_arms("extensor_carpi_radialis_longus", &["ECRL"])
}

/// Elbow round E3: brachioradialis's one line against `ettema1998`'s
/// proximal and distal segments together (29.6 to 79.9, 49.7 to 115.7 and
/// 52.4 to 175.5 mm), by the ECRB line test's criterion. Ettema strung the
/// most proximal and the most distal fibre bundles of the long origin; the
/// model's single line stands for the whole muscle, whose origin lies
/// between them, so its range is the range of both (judged).
#[test]
fn the_brachioradialis_line_turns_the_elbow_as_ettemas_three_arms_do() -> TestResult {
    line_turns_the_elbow_as_ettemas_arms("brachioradialis", &["BR-p", "BR-d"])
}

/// Elbow round E3: pronator teres's humeral line (origin at
/// `frangiamore2018`'s measured centre since own-mesh stage 4b) against
/// `ettema1998`'s three arms (17.4 to 37.4, 17.3 to 25.0 and 10.5 to 24.8
/// mm), by the ECRB line test's criterion. The model lies below all three
/// arms at 60° (14.7 mm mid-prone); its peak, 18.8 mm at 101°, matches
/// `murray2002`'s ten arms (17 ± 3 mm at 100°), which Ettema's arms exceed.
#[test]
fn the_pronator_teres_line_turns_the_elbow_as_ettemas_three_arms_do() -> TestResult {
    line_turns_the_elbow_as_ettemas_arms("pronator_teres", &["PT"])
}

/// Elbow round E3: flexor carpi radialis's line (the origin the atlas
/// draws, carried) against `ettema1998`'s three arms (−4.1 to 4.0, 5.4 to
/// 7.8 and 6.2 to 11.9 mm), by the ECRB line test's criterion. The model
/// bends the elbow by about 11 to 12 mm at every angle: too much at 60 and
/// 85°. Its origin lies 12.7 mm above the axis and 1 mm in front of it;
/// strings fitted to Ettema's arms start 4 to 8 mm above it and 2 to 12 mm
/// behind it (derived, E3).
#[test]
fn the_fcr_line_turns_the_elbow_as_ettemas_three_arms_do() -> TestResult {
    line_turns_the_elbow_as_ettemas_arms("flexor_carpi_radialis", &["FCR"])
}

/// Elbow round E3: flexor carpi ulnaris's humeral line (the origin the
/// atlas draws, carried) against `ettema1998`'s three arms (−1.6 to 1.4,
/// 3.7 to 5.4 and 5.6 to 7.3 mm), by the ECRB line test's criterion.
#[test]
fn the_fcu_line_turns_the_elbow_as_ettemas_three_arms_do() -> TestResult {
    line_turns_the_elbow_as_ettemas_arms("flexor_carpi_ulnaris", &["FCU"])
}

/// Elbow round E2 (research lane R50a section 4.2, test 3): ECRB's
/// sarcomere length as the elbow bends, beside `lieber1997acta`'s surgical
/// measurements. Printed, not asserted. Lieber measured 13 tennis-elbow
/// patients (8 men, 5 women, median 53 y) under regional anaesthesia by
/// laser diffraction of the distal fibres, the forearm pronated and the
/// wrist "neutral" but not checked, at about 0, 30, 60 and 95° of elbow
/// flexion. The paper prints only means, pooled over two groups whose
/// curves are shifted by 30° (positions A to E), with no spreads, so no
/// band can be drawn. R50a read each group's means from Fig. 2 and the
/// pooled values (derived; seven patients with their minimum at 30°, six at
/// 60°; the sexes within each group are not reported). The model: rigid
/// tendon, forearm pronated 60°, wrist straight, the other joints at zero;
/// fibre length over optimal times 2.7 µm, pennation's width kept
/// (`norm_fibre_length`).
#[test]
fn ecrb_sarcomere_change_with_elbow_beside_lieber_1997() -> TestResult {
    let arm = common::variant::arm(Tendon::Rigid)?;
    let brevis = "extensor_carpi_radialis_brevis";
    let optimal = 2.7;
    let angles = [0.0, 30.0, 60.0, 95.0];
    let model: Vec<f64> = angles
        .iter()
        .map(|flexion| -> Result<f64, Box<dyn Error>> {
            let q = pose(
                &arm,
                &[("elbow_flexion", *flexion), ("forearm_pronation", 60.0)],
            )?;
            Ok(optimal * norm_fibre_length(&arm, brevis, &q)?)
        })
        .collect::<Result<_, _>>()?;
    // R50a section 2.2 (derived from lieber1997acta's Fig. 2 and its pooled
    // means), µm at 0, 30, 60 and 95°.
    let minimum_at_30 = [3.62, 3.33, 3.92, 3.45];
    let minimum_at_60 = [3.49, 3.75, 3.35, 3.68];
    // lieber1997acta's pooled relative positions A to E (measured; the two
    // groups shifted by 30° and pooled, so not angles).
    let pooled = [3.49, 3.68, 3.34, 3.81, 3.45];
    println!("ECRB sarcomere length (µm), forearm pronated 60°, wrist straight");
    println!("elbow | model (change) | Lieber, minimum at 30° (7) | minimum at 60° (6)");
    for (index, angle) in angles.iter().enumerate() {
        println!(
            "{angle:>4.0}° | {:.2} ({:+.2}) | {:.2} ({:+.2}) | {:.2} ({:+.2})",
            model[index],
            model[index] - model[0],
            minimum_at_30[index],
            minimum_at_30[index] - minimum_at_30[0],
            minimum_at_60[index],
            minimum_at_60[index] - minimum_at_60[0]
        );
    }
    let (first, second) = (
        minimum_at_30[3] - minimum_at_30[0],
        minimum_at_60[3] - minimum_at_60[0],
    );
    println!(
        "net change from 0 to 95°: model {:+.2} µm; the groups {first:+.2} and {second:+.2}, \
         {:+.2} µm weighted by number (7 and 6)",
        model[3] - model[0],
        (7.0 * first + 6.0 * second) / 13.0
    );
    println!("Lieber's pooled positions A to E: {pooled:?} µm");
    Ok(())
}

/// The model's wrist moment arms beside those measured: about flexion and
/// about deviation, each as the mean over the sweep and at neutral.
struct WristArms {
    flexion_mean: f64,
    flexion_neutral: f64,
    deviation_mean: f64,
    deviation_neutral: f64,
}

/// The wrist moment arms of the muscle the measurements call
/// `abbreviation`: for a muscle the atlas draws as two heads, the mean of
/// the heads weighted by peak force.
fn wrist_arms(arm: &Arm, abbreviation: &str) -> Result<WristArms, Box<dyn Error>> {
    let heads: &[&str] = match abbreviation {
        "ECRL" => &["extensor_carpi_radialis_longus"],
        "ECRB" => &["extensor_carpi_radialis_brevis"],
        "ECU" => &["extensor_carpi_ulnaris", "extensor_carpi_ulnaris_ulnar"],
        "FCR" => &["flexor_carpi_radialis"],
        "FCU" => &["flexor_carpi_ulnaris", "flexor_carpi_ulnaris_ulnar"],
        "PL" => &["palmaris_longus"],
        "FDS" => &[
            "flexor_digitorum_superficialis",
            "flexor_digitorum_superficialis_radial",
        ],
        "FDP" => &["flexor_digitorum_profundus"],
        "FPL" => &["flexor_pollicis_longus"],
        "EDC" => &["extensor_digitorum"],
        "EDM" => &["extensor_digiti_minimi"],
        "EIP" => &["extensor_indicis"],
        "EPL" => &["extensor_pollicis_longus"],
        "EPB" => &["extensor_pollicis_brevis"],
        "APL" => &["abductor_pollicis_longus"],
        other => return Err(format!("no model muscle for {other}").into()),
    };
    let neutral = pose(arm, NEUTRAL)?;
    let mut sums = [0.0; 4];
    let mut total = 0.0;
    for head in heads {
        let index = arm
            .muscle(head)
            .ok_or_else(|| format!("no muscle {head}"))?;
        let force = arm.model.muscles()[index].parameters.max_isometric_force;
        total += force;
        let values = [
            mean_moment_arm(arm, head, "wrist_flexion", &FLEXION_SWEEP, NEUTRAL)?,
            moment_arm(arm, head, "wrist_flexion", &neutral)?,
            mean_moment_arm(arm, head, "wrist_deviation", &DEVIATION_SWEEP, NEUTRAL)?,
            moment_arm(arm, head, "wrist_deviation", &neutral)?,
        ];
        for (sum, value) in sums.iter_mut().zip(values) {
            *sum += force * value;
        }
    }
    Ok(WristArms {
        flexion_mean: sums[0] / total,
        flexion_neutral: sums[1] / total,
        deviation_mean: sums[2] / total,
        deviation_neutral: sums[3] / total,
    })
}

#[test]
fn wrist_moment_arms_compared_with_measurements() -> TestResult {
    let arm = common::variant::arm(Tendon::Rigid)?;
    // Garland, Shah & Kedgley (2018), table 1: moment arms of six tendons in
    // ten cadaver wrists from tendon travel over each specimen's range of
    // passive motion, forearm in neutral rotation; mean and SD. The model's
    // counterpart is its moment arm averaged over the middle of its range.
    let table = measurements("a_garland2018_table1_wrist_moment_arms.csv")?;
    let measured = |muscle: &str, motion: &str| -> Result<(f64, f64), Box<dyn Error>> {
        let found = table
            .iter()
            .find(|row| {
                row.get("abbreviation").map(String::as_str) == Some(muscle)
                    && row.get("motion").map(String::as_str) == Some(motion)
                    && row.get("technique").map(String::as_str) == Some("tendon excursion")
            })
            .ok_or_else(|| format!("no measurement of {muscle} in {motion}"))?;
        Ok((
            number(found, "moment_arm_mean_m")?,
            number(found, "moment_arm_sd_m")?,
        ))
    };
    println!("muscle motion: model mean (mm) | measured mean (SD) | difference in SDs");
    let mut far: Vec<(String, f64)> = Vec::new();
    for muscle in ["FCR", "FCU", "ECRL", "ECRB", "ECU", "APL"] {
        let model = wrist_arms(&arm, muscle)?;
        for (motion, value) in [
            ("flexion-extension", model.flexion_mean),
            ("radial-ulnar deviation", model.deviation_mean),
        ] {
            let (mean, sd) = measured(muscle, motion)?;
            let deviations = (value - mean) / sd;
            println!(
                "{muscle} {motion}: {:.1} | {:.1} ({:.1}) | {deviations:+.1}",
                value * 1e3,
                mean * 1e3,
                sd * 1e3
            );
            if deviations.abs() > 2.0 {
                far.push((format!("{muscle} {motion}"), deviations));
            }
        }
    }
    // All twelve are within two standard deviations of the measured mean
    // since carpus round 3. Until then two were not, the flexion moment arms
    // of the two tendons that lie beside the wrist, where the atlas path
    // disagreed with research:
    //
    // - Extensor carpi ulnaris was measured as a weak extensor (−4.0 mm, SD
    //   0.9). Held only on the ulna, its tendon moved in front of the axis
    //   as the forearm turned to neutral (+2.1 mm). It is now also held
    //   over the triquetrum by the extensor retinaculum, which wraps the
    //   ulna without attaching to it and turns with the carpus.
    // - Abductor pollicis longus was measured as a wrist flexor (6.8 mm, SD
    //   1.9). The atlas drew its tendon 5–9 mm behind the flexion axis; it is
    //   now held at the radial styloid where MRI puts its line, 10.7 mm in
    //   front of the axis (garland2018), and its excursion moment arm is
    //   compared here, independently of that.
    let names: Vec<&str> = far.iter().map(|(name, _)| name.as_str()).collect();
    assert!(names.is_empty(), "{far:?}");

    // Loren et al. (1996) and Brand & Hollister (1993), as plotted by
    // Gonzalez, Buchanan & Delp (1997), figure 3: moment arms in the neutral
    // wrist. Read from a figure to ±1.5 mm, and the original sources were
    // not read, so they are shown beside the model and only the signs of
    // the larger ones (over 8 mm) are held to.
    let plotted = measurements("a_gonzalez1997_fig3_experimental_wrist_moment_arms.csv")?;
    println!("muscle source motion: model at neutral (mm) | read from the figure (mm)");
    let mut disagreements = Vec::new();
    for found in &plotted {
        let muscle = found.get("abbreviation").ok_or("no abbreviation")?;
        let motion = found.get("motion").ok_or("no motion")?;
        let model = wrist_arms(&arm, muscle)?;
        let value = if motion.contains("flexion") {
            model.flexion_neutral
        } else {
            model.deviation_neutral
        };
        let read = number(found, "moment_arm_m")?;
        println!(
            "{muscle} {} {motion}: {:.1} | {:.1}",
            found.get("original_source").map_or("", String::as_str),
            value * 1e3,
            read * 1e3
        );
        if read.abs() > 0.008 && value * read <= 0.0 {
            disagreements.push(format!("{muscle} {motion}"));
        }
    }
    assert!(disagreements.is_empty(), "{disagreements:?}");
    Ok(())
}

#[test]
fn tendons_held_by_the_retinacula_keep_their_wrist_moment_arms() -> TestResult {
    // Target T-W1 of R18d: measured wrist moment arms are "consistent
    // throughout a full range of flexion–extension" (horii1993, abstract),
    // and in the OpenSim wrist model (gonzalez1997) ECRB's changes by 2 %
    // and ECRL's by 10 % from the straight wrist to 45° of extension. The
    // extensors under the extensor retinaculum, FCR in its tunnel and the
    // finger flexors under the flexor retinaculum must keep their moment
    // arm within 10 per cent over 45° towards the side they lie on, where a
    // free tendon would bowstring (ECRB rose 46 %, ECRL 57 % and FCR 36 %
    // before they were held; R18d section 7.2). Palmaris longus, which runs
    // over the flexor retinaculum, not under it, is free to bowstring.
    //
    // Hand round H2s (the lead's decision after H2r): horii1993 measured the
    // five prime wrist tendons (FCR, FCU, ECRL, ECRB, ECU), not the finger
    // flexors. FDS and FDP have their own measured wrist levers
    // (armstrong1978 and rolecki1978, the same four hands): 14.9 mm in
    // flexion against 10.3 (FDS) and 9.3 mm (FDP) in extension, so a lever
    // held within 10 % from straight to 45° of flexion is what their own
    // measurement contradicts. Holding them to a wrist muscle's window was
    // not like for like; they are held to their own measurement in
    // `finger_flexors::the_finger_flexors_wrist_levers_lie_within_the_four_hands`
    // and only printed here. This replaces an unlike target with a like one:
    // every other tendon keeps the same 10 % window, so no wrist muscle's
    // window changes.
    let own_measurement = [
        "flexor_digitorum_superficialis",
        "flexor_digitorum_superficialis_radial",
        "flexor_digitorum_profundus",
    ];
    let arm = common::variant::arm(Tendon::Rigid)?;
    let at = |angle: f64| pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", angle)]);
    println!("muscle: wrist moment arm straight | at 45° towards its side (mm) | ratio");
    let mut ratios = HashMap::new();
    for (muscle, towards) in [
        ("extensor_carpi_radialis_brevis", -45.0),
        ("extensor_carpi_radialis_longus", -45.0),
        ("extensor_digitorum", -45.0),
        ("extensor_indicis", -45.0),
        ("extensor_digiti_minimi", -45.0),
        ("extensor_pollicis_longus", -45.0),
        ("flexor_carpi_radialis", 45.0),
        ("flexor_digitorum_superficialis", 45.0),
        ("flexor_digitorum_superficialis_radial", 45.0),
        ("flexor_digitorum_profundus", 45.0),
        ("flexor_pollicis_longus", 45.0),
        ("palmaris_longus", 45.0),
    ] {
        let straight = moment_arm(&arm, muscle, "wrist_flexion", &at(0.0)?)?;
        let bent = moment_arm(&arm, muscle, "wrist_flexion", &at(towards)?)?;
        let ratio = bent / straight;
        println!(
            "{muscle}: {:.1} | {:.1} | {ratio:.2}",
            straight * 1e3,
            bent * 1e3
        );
        ratios.insert(muscle, ratio);
    }
    for (muscle, ratio) in &ratios {
        if own_measurement.contains(muscle) {
            println!("{muscle}: {ratio:.2}, held to its own measured levers (finger_flexors.rs)");
        } else if *muscle == "palmaris_longus" {
            assert!(*ratio > 1.1, "{muscle} {ratio:.2}");
        } else {
            assert!((0.9..=1.1).contains(ratio), "{muscle} {ratio:.2}");
        }
    }
    Ok(())
}

#[test]
fn forearm_rotation_moment_arms_compared_with_measurements() -> TestResult {
    let arm = common::variant::arm(Tendon::Rigid)?;
    let at = |muscle: &str, elbow: f64, pronation: f64| -> Result<f64, Box<dyn Error>> {
        let q = pose(
            &arm,
            &[("elbow_flexion", elbow), ("forearm_pronation", pronation)],
        )?;
        moment_arm(&arm, muscle, "forearm_pronation", &q)
    };

    // Ettema, Styles & Kippers (1998), table 2: moment arms about the
    // forearm's axis (pronation positive) in three embalmed arms at −30°, 0°
    // and 30° of forearm rotation, elbow in mid-range. The table does not
    // say which way its forearm angle runs. Its brachioradialis supinates at
    // −30° and not at 30°, and that muscle turns the forearm towards neutral
    // from either side, so −30° is the pronated position: the table's angle
    // is supination. The model is held to the range of the three specimens
    // widened by 3 mm either way.
    let table = measurements("a_ettema1998_table2_elbow_forearm_moment_arms.csv")?;
    println!("muscle at rotation: model (mm) | three specimens' range (mm)");
    for (model, source, segments) in [
        ("biceps_long", "biceps brachii long head", &[""][..]),
        ("biceps_short", "biceps brachii short head", &[""][..]),
        ("pronator_teres", "pronator teres", &[""][..]),
        (
            "pronator_quadratus",
            "pronator quadratus",
            &["proximal", "distal"][..],
        ),
        (
            "supinator",
            "supinator",
            &["proximal", "intermediate", "distal"][..],
        ),
        (
            "brachioradialis",
            "brachioradialis",
            &["proximal", "distal"][..],
        ),
    ] {
        for degrees in [-30.0, 0.0, 30.0] {
            let values: Vec<f64> = table
                .iter()
                .filter(|row| {
                    row.get("muscle").map(String::as_str) == Some(source)
                        && row
                            .get("segment")
                            .is_some_and(|segment| segments.contains(&segment.as_str()))
                        && row.get("motion").map(String::as_str)
                            == Some("forearm pronation-supination")
                        && row
                            .get("joint_angle_orig")
                            .and_then(|angle| angle.parse::<f64>().ok())
                            == Some(-degrees)
                })
                .map(|row| number(row, "moment_arm_m"))
                .collect::<Result<_, _>>()?;
            assert!(values.len() >= 3, "{source} at {degrees}°: {values:?}");
            let (low, high) = values
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
                    (low.min(*value), high.max(*value))
                });
            let found = at(model, 90.0, degrees)?;
            println!(
                "{model} at {degrees}° of pronation: {:.1} | {:.1} to {:.1}",
                found * 1e3,
                low * 1e3,
                high * 1e3
            );
            assert!(
                (low - 0.003..=high + 0.003).contains(&found),
                "{model} at {degrees}°: {:.1} mm, measured {:.1} to {:.1} mm",
                found * 1e3,
                low * 1e3,
                high * 1e3
            );
        }
    }

    // Flexor carpi radialis is the exception. The three specimens' flexor
    // carpi radialis pronated with 5.1 to 6.6 mm in neutral rotation; the
    // model's does so with under 1 mm there and at most 4.5 mm (in
    // supination). The model's path runs straight from the medial
    // epicondyle to where the tendon leaves the muscle bellies in the
    // middle of the forearm, close to the forearm's axis, and so lacks most
    // of the muscle's slant across the forearm.
    let radialis = at("flexor_carpi_radialis", 90.0, 0.0)?;
    println!(
        "flexor_carpi_radialis at 0°: {:.1} | 5.1 to 6.6",
        radialis * 1e3
    );
    assert!((-0.001..0.003).contains(&radialis), "{radialis}");

    // Murray, Delp & Buchanan (1995): the biceps' largest supination moment
    // arm in two arms was 11.3 and 13.6 mm with the elbow flexed 85° and
    // 7.0 and 7.5 mm with it flexed 45°; pronator teres' largest pronation
    // moment arm was about 5 and 7.5 mm, near neutral rotation.
    let largest = |muscle: &str, elbow: f64| -> Result<(f64, f64), Box<dyn Error>> {
        let mut peak = (0.0_f64, 0.0);
        for step in -16..=15 {
            let degrees = 5.0 * f64::from(step);
            let found = at(muscle, elbow, degrees)?;
            if found.abs() > peak.0.abs() {
                peak = (found, degrees);
            }
        }
        Ok(peak)
    };
    let (flexed, at_flexed) = largest("biceps_long", 85.0)?;
    let (extended, at_extended) = largest("biceps_long", 45.0)?;
    let (pronator, at_pronator) = largest("pronator_teres", 85.0)?;
    println!(
        "largest: biceps {:.1} mm at {at_flexed}° of rotation (elbow 85°), {:.1} mm at \
         {at_extended}° (elbow 45°); pronator teres {:.1} mm at {at_pronator}°",
        flexed * 1e3,
        extended * 1e3,
        pronator * 1e3
    );
    // The model's biceps is within 2.5 mm of the smaller measured arm with
    // the elbow flexed. Its supination moment arm falls as the elbow
    // straightens, as measured, but by less (the measured arms fell by 34
    // and 48 per cent between 85° and 45°).
    assert!((-0.0136..=-0.0088).contains(&flexed), "{flexed}");
    assert!(extended.abs() < flexed.abs());
    assert!((0.004..=0.009).contains(&pronator), "{pronator}");
    assert!(at_pronator.abs() <= 30.0);

    // Haugstvedt, Berger & Berglund (2001), figure 3: eight arms, elbow at
    // 90°, read from the figure. Shown beside the model; supination is
    // positive in the figure and the angle is supination.
    let figure = measurements("a_haugstvedt2001_fig3_forearm_rotation_moment_arms.csv")?;
    println!("muscle at pronation: model (mm) | read from the figure (mm)");
    for found in &figure {
        let (muscle, heads): (&str, &[&str]) = match found.get("muscle").map(String::as_str) {
            Some("biceps brachii") => ("biceps", &["biceps_long"]),
            Some("supinator") => ("supinator", &["supinator"]),
            Some("pronator teres") => ("pronator teres", &["pronator_teres"]),
            Some("pronator quadratus") => ("pronator quadratus", &["pronator_quadratus"]),
            Some("extensor carpi ulnaris") => {
                ("extensor carpi ulnaris", &["extensor_carpi_ulnaris"])
            }
            Some("flexor carpi ulnaris") => ("flexor carpi ulnaris", &["flexor_carpi_ulnaris"]),
            _ => continue,
        };
        let pronation = -number(found, "forearm_rotation_angle_orig")?;
        // The model's forearm stops short of 90° either way.
        let pronation = pronation.clamp(-85.0, 76.9);
        let value = at(heads[0], 90.0, pronation)?;
        println!(
            "{muscle} {} at {pronation:.0}°: {:.1} | {:.1}",
            found.get("sub_region").map_or("", String::as_str),
            value * 1e3,
            -number(found, "moment_arm_m")? * 1e3
        );
    }
    Ok(())
}

/// Elbow round E1: the biceps's supination moment arm with the elbow at
/// 90°, at 60° of pronation, neutral and 60° of supination, against the
/// eight native arms of Schmidt et al. 2019 (`schmidt2019`, full; 8 men, 61
/// y; the slope of supination torque against tendon load on an elbow
/// simulator; mean ± 2 SD of their Table I, computed here). The tendon
/// there was pulled as one; both of the model's heads, which share the
/// measured insertion and its shaft cylinder, are held to it. All eight
/// arms were men's: the female half is missing.
#[test]
fn the_biceps_supinates_as_schmidt_2019_measured() -> TestResult {
    let arm = common::variant::arm(Tendon::Rigid)?;
    let table = measurements("a_schmidt2019_table1_biceps_supination_moment_arms.csv")?;
    println!("muscle at pronation: model (mm) | measured mean ± SD (mm), z");
    let mut outside = Vec::new();
    for found in &table {
        let pronation = number(found, "forearm_pronation_deg")?;
        let (mean, sd) = (
            number(found, "supination_moment_arm_mean_m")?,
            number(found, "supination_moment_arm_sd_m")?,
        );
        for muscle in ["biceps_long", "biceps_short"] {
            let q = pose(
                &arm,
                &[
                    ("elbow_flexion", number(found, "elbow_flexion_deg")?),
                    ("forearm_pronation", pronation),
                ],
            )?;
            // Supination is negative about the model's pronation coordinate.
            let supinating = -moment_arm(&arm, muscle, "forearm_pronation", &q)?;
            let z = (supinating - mean) / sd;
            println!(
                "{muscle} at {pronation:+.0}°: {:.1} | {:.2} ± {:.2}, z {z:+.2}",
                supinating * 1e3,
                mean * 1e3,
                sd * 1e3
            );
            if z.abs() > 2.0 {
                outside.push(format!("{muscle} at {pronation:+.0}°: z {z:+.2}"));
            }
        }
    }
    assert!(outside.is_empty(), "outside 2 SD: {outside:?}");
    Ok(())
}

/// Own-mesh stage 6: the biceps's path length is continuous where its
/// contact with the radius's shaft crosses the shaft's end. Own-mesh stage 5
/// (`examples/path_jumps.rs`, `grid`) found the length jumping there by 6.1
/// and 7.4 mm on the default model at 25-27° of flexion in strong pronation
/// (+70° and +80°), and by up to 16.8 mm on the mean bones, because a path
/// that would touch the shaft beyond its end was left straight through it.
/// The sweep reaches those poses: elbow flexion 0-140° in 0.1° steps at
/// every 10° of forearm rotation from −80° to +80°, every other coordinate
/// zero. A smooth length's second difference over such a step is of the
/// order of 0.1 µm; a jump is millimetres. Every pose must have a path.
#[test]
fn the_biceps_path_length_is_continuous_past_the_radius_shafts_end() -> TestResult {
    const JUMP: f64 = 1e-6;
    let arm = common::variant::arm(Tendon::Rigid)?;
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow_flexion")?;
    let turn = arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?;
    let mut base = DVector::zeros(arm.coordinates.len());
    if let Some(index) = arm.coordinate(biomech_arm::grasp::GRASP) {
        base[index] = arm.coordinates[index].reference;
    }
    let muscles = arm.model.muscles();
    let mut found = Vec::new();
    for name in ["biceps_long", "biceps_short"] {
        let muscle = muscles
            .iter()
            .find(|m| m.name == name)
            .ok_or("no such muscle")?;
        for rotation in (-8..=8).map(|k| f64::from(k) * 10.0) {
            let lengths = (0..=1400)
                .map(|k| {
                    let mut q = base.clone();
                    q[elbow] = (f64::from(k) * 0.1).to_radians();
                    q[turn] = rotation.to_radians();
                    Ok(muscle.path.state(arm.model.skeleton(), &q)?.length)
                })
                .collect::<Result<Vec<f64>, Box<dyn Error>>>()?;
            let worst = (1..1400)
                .map(|k| (k, lengths[k + 1] - 2.0 * lengths[k] + lengths[k - 1]))
                .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
                .ok_or("no steps")?;
            if worst.1.abs() > JUMP {
                found.push(format!(
                    "{name} at {rotation:+.0}° of pronation: {:+.3} mm at elbow {:.1}°",
                    worst.1 * 1e3,
                    worst.0 as f64 * 0.1
                ));
            }
        }
    }
    assert!(found.is_empty(), "the length jumps: {found:?}");
    Ok(())
}

#[test]
fn moment_arms_compared_with_the_published_models() -> TestResult {
    // The published model the fibre lengths come from (Holzbaur, Murray &
    // Delp 2005, table 1) lists an "average moment arm" for each muscle
    // without saying about which joint or over which range; for the muscles
    // below the joint follows from the sign and the muscle's action. The
    // wrist model it grew from (Gonzalez, Buchanan & Delp 1997, table 1)
    // gives each muscle's wrist flexion moment arm in the neutral wrist and
    // defines its own average as the mean between ±70°. These are other
    // models' values, not measurements, so the model is held to them only
    // loosely: the same sign as the first, and between half and twice the
    // size of each, with the exceptions listed.
    let arm = common::variant::arm(Tendon::Rigid)?;
    let published = measurements("b_holzbaur2005_table1_muscle_parameters.csv")?;
    let wrist_model = measurements("b_gonzalez1997_table1_model_wrist_moment_arms.csv")?;
    let sweep: Vec<f64> = (-7..=7).map(|step| 10.0 * f64::from(step)).collect();
    println!("muscle: model mean over ±70° (mm), at neutral | Holzbaur 2005 average | Gonzalez 1997 at neutral");
    let mut outside = Vec::new();
    for muscle in [
        "ECRL", "ECRB", "FCR", "FCU", "PL", "FDS", "FDP", "FPL", "EDC", "EIP", "EPL",
    ] {
        let heads: &[&str] = match muscle {
            "ECRL" => &["extensor_carpi_radialis_longus"],
            "ECRB" => &["extensor_carpi_radialis_brevis"],
            "FCR" => &["flexor_carpi_radialis"],
            "FCU" => &["flexor_carpi_ulnaris"],
            "PL" => &["palmaris_longus"],
            "FDS" => &["flexor_digitorum_superficialis"],
            "FDP" => &["flexor_digitorum_profundus"],
            "FPL" => &["flexor_pollicis_longus"],
            "EDC" => &["extensor_digitorum"],
            "EIP" => &["extensor_indicis"],
            _ => &["extensor_pollicis_longus"],
        };
        let mean = mean_moment_arm(&arm, heads[0], "wrist_flexion", &sweep, NEUTRAL)?;
        let neutral = moment_arm(&arm, heads[0], "wrist_flexion", &pose(&arm, NEUTRAL)?)?;
        // The published model has the finger muscles as one compartment per
        // finger; their average moment arms differ little, so take the mean.
        let rows: Vec<f64> = published
            .iter()
            .filter(|row| {
                row.get("abbreviation").is_some_and(|name| {
                    name == muscle
                        || (["FDS", "FDP", "EDC"].contains(&muscle)
                            && name.starts_with(muscle)
                            && name.len() == muscle.len() + 1)
                        || (muscle == "EIP" && name == "EIP")
                })
            })
            .map(|row| number(row, "average_moment_arm_m"))
            .collect::<Result<_, _>>()?;
        assert!(!rows.is_empty(), "{muscle} is not in the published table");
        let average = rows.iter().sum::<f64>() / rows.len() as f64;
        let at_neutral = wrist_model
            .iter()
            .find(|row| {
                row.get("abbreviation").map(String::as_str) == Some(muscle)
                    && row.get("posture").map(String::as_str) == Some("neutral wrist")
            })
            .map(|row| number(row, "moment_arm_m"))
            .transpose()?;
        println!(
            "{muscle}: {:.1}, {:.1} | {:.1} | {}",
            mean * 1e3,
            neutral * 1e3,
            average * 1e3,
            at_neutral.map_or("—".to_string(), |value| format!("{:.1}", value * 1e3))
        );
        assert!(mean * average > 0.0, "{muscle} acts the other way");
        let ratios = [
            mean.abs() / average.abs(),
            at_neutral.map_or(1.0, |value| neutral.abs() / value.abs()),
        ];
        if ratios.iter().any(|ratio| !(0.5..=2.0).contains(ratio)) {
            outside.push(muscle);
        }
    }
    assert!(outside.is_empty(), "{outside:?}");
    Ok(())
}

/// The torque about a coordinate from the muscles' passive forces alone
/// (every muscle at rest): the part that flexes and the part that extends.
fn passive(arm: &Arm, coordinate: &str, q: &DVector<f64>) -> Result<(f64, f64), Box<dyn Error>> {
    let index = arm.coordinate(coordinate).ok_or("no coordinate")?;
    let (mut positive, mut negative) = (0.0, 0.0);
    for muscle in arm.model.muscles() {
        let path = muscle.path.state(arm.model.skeleton(), q)?;
        let torque = path.moment_arms[index]
            * muscle
                .parameters
                .equilibrium(path.length, 0.0, 0.01)?
                .tendon_force;
        if torque > 0.0 {
            positive += torque;
        } else {
            negative -= torque;
        }
    }
    Ok((positive, negative))
}

#[test]
fn wrist_strength_compared_with_measurements() -> TestResult {
    // Delp, Grierson & Buchanan (1996): the largest isometric wrist moments
    // of ten men over the range of motion, shoulder abducted 90°, elbow at
    // 90°. The men's size is not recorded, so the model is not scaled: it
    // stands for a man of 1.72 m and 65 kg. Each muscle is driven as the
    // men drove theirs (muscle refit round, R19c): in flexion and
    // extension the finger muscles of the working side with the wrist's
    // (the men were told to include them), the agonists' drive falling to
    // 0.4 at the end of the range where they are longest, the wrist
    // extensors co-contracting at 0.25 in mid-range flexion; in deviation
    // the fingers free, their muscles at R19c's judged 0.30 (flexors) and
    // 0.15 (extensors), the radial deviators at 0.26 in ulnar pulls and the
    // finger extensors at 0.63 in radial pulls (rezende2023).
    let arm = common::variant::arm(Tendon::Rigid)?;
    let protocol = |coordinate: &str| {
        if coordinate == "wrist_deviation" {
            Protocol::Delp1996Deviation
        } else {
            Protocol::Delp1996FlexionExtension
        }
    };
    let strength = |arm: &Arm, coordinate: &str, q: &DVector<f64>| {
        strength_as(arm, coordinate, q, protocol(coordinate))
    };
    let table = measurements("c_delp1996_wrist_isometric_moments.csv")?;
    let peak = |group: &str| -> Result<(f64, f64, f64, f64), Box<dyn Error>> {
        let found = table
            .iter()
            .find(|row| {
                row.get("quantity")
                    .is_some_and(|q| q.starts_with("peak maximum isometric moment"))
                    && row.get("muscle_group").map(String::as_str) == Some(group)
            })
            .ok_or_else(|| format!("no peak moment for {group}"))?;
        Ok((
            number(found, "moment_mean_Nm")?,
            number(found, "moment_sd_Nm")?,
            number(found, "moment_min_Nm")?,
            number(found, "moment_max_Nm")?,
        ))
    };
    // The model's largest moment each way over the wrist's range.
    let largest = |coordinate: &str, held: &str| -> Result<(f64, f64, f64, f64), Box<dyn Error>> {
        let index = arm.coordinate(coordinate).ok_or("no coordinate")?;
        let [low, high] = arm.coordinates[index].range.map(f64::to_degrees);
        let mut best = (0.0_f64, 0.0, 0.0_f64, 0.0);
        let mut angle = (low / 5.0).ceil() * 5.0;
        while angle <= high {
            let q = pose(
                &arm,
                &[("elbow_flexion", 90.0), (coordinate, angle), (held, 0.0)],
            )?;
            let (positive, negative) = strength(&arm, coordinate, &q)?;
            if positive > best.0 {
                best.0 = positive;
                best.1 = angle;
            }
            if negative > best.2 {
                best.2 = negative;
                best.3 = angle;
            }
            angle += 5.0;
        }
        Ok(best)
    };
    println!(
        "wrist flexion angle: flexion moment N·m (of which passive) | extension moment (passive)"
    );
    for step in -7..=8 {
        let angle = 10.0 * f64::from(step);
        let q = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", angle)])?;
        let (flexion, extension) = strength(&arm, "wrist_flexion", &q)?;
        let (passive_flexion, passive_extension) = passive(&arm, "wrist_flexion", &q)?;
        println!(
            "{angle:.0}°: {flexion:.1} ({passive_flexion:.1}) | {extension:.1} ({passive_extension:.1})"
        );
    }
    let (flexion, at_flexion, extension, at_extension) =
        largest("wrist_flexion", "wrist_deviation")?;
    let (ulnar, at_ulnar, radial, at_radial) = largest("wrist_deviation", "wrist_flexion")?;
    println!("direction: model peak N·m at angle | measured mean (SD), least to greatest");
    let mut deviations = Vec::new();
    for (name, group, model, angle) in [
        ("flexion", "wrist flexors", flexion, at_flexion),
        ("extension", "wrist extensors", extension, at_extension),
        ("radial deviation", "radial deviators", radial, at_radial),
        ("ulnar deviation", "ulnar deviators", ulnar, at_ulnar),
    ] {
        let (mean, sd, least, greatest) = peak(group)?;
        println!(
            "{name}: {model:.1} at {angle:.0}° | {mean} ({sd}), {least} to {greatest} | {:+.1} SD",
            (model - mean) / sd
        );
        deviations.push((model - mean) / sd);
    }
    // Extension within one standard deviation of the ten men's mean. Radial
    // and ulnar deviation are checked in Delp's own posture (forearm
    // palm-horizontal, three wrist angles) by
    // `wrist_deviation_strength_compared_with_delp_1996_in_its_posture`
    // (carpus round 5); the thumb-up sweep above is printed for comparison.
    //
    // Failing from modelling round M-A (issue I47) to the line-model round
    // wrist-hand: extension peaked at 11.5 N·m at 45° of extension, +2.1
    // SD, because the radial extensors' tendons ran straight across the
    // back of the extended wrist and gained leverage (bowstringing; ECRB
    // 11.0 mm straight, 16.1 mm at 45°, R18d section 7). The extensor
    // retinaculum holds them (azad2022, brody2015, shah2020), and measured
    // moment arms stay nearly constant (horii1993); held on their wrist
    // cylinders the model's peak is 7.6 N·m at 45°, +0.3 SD, as R18d
    // derived (7.3 to 7.9 N·m).
    assert!(deviations[1].abs() < 1.0, "extension {deviations:?}");
    // The measured extension moment was nearly constant from 30° of flexion
    // to 70° of extension; the model's stays within 30 per cent of its peak
    // from 30° of flexion to 60° of extension, and has fallen to 60 per cent
    // of it at 70° of extension.
    for angle in [-60.0, -40.0, -10.0, 20.0, 30.0] {
        let q = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", angle)])?;
        let (_, found) = strength(&arm, "wrist_flexion", &q)?;
        assert!(
            found > 0.7 * extension,
            "extension {found:.1} N·m at {angle}°"
        );
    }
    // Flexion at 40°, the angle where the ten men's average curve peaked, is
    // compared with that curve's own value there (11.1 N·m, Fig. 2's 95 per
    // cent interval giving the spread) by
    // `wrist_flexion_moment_at_40_degrees_compared_with_the_ten_men_s_mean`
    // (carpus round 5). Until then it was compared here with the mean of
    // each man's own peak (12.2, SD 3.7), which is not the value of the mean
    // curve at any angle: each man peaked somewhere between 0° and 70° of
    // flexion, and the mean of the peaks lies above the mean curve's peak.
    // Line-model round wrist-hand found 15.7 N·m there (+0.95 SD of the
    // peaks; 17.6, +1.5 SD, with the flexors free to bowstring). The model's
    // flexion moment goes on
    // rising as the wrist extends, to a peak at 50° of extension about two
    // standard deviations above the men's peak, where theirs fell. Holding
    // the tendons did not move that peak (19.3 against 19.2 N·m): with the
    // wrist extended the flexors were already on their cylinders. Its flexors are
    // near their optimal length with the wrist straight (the rule for
    // muscles without a measurement puts 0.94 of optimal at the middle of
    // each muscle's range) and their leverage hardly changes with wrist
    // angle, so they are strongest where they are longest. Fibres that
    // reached optimal length only at 40° of flexion would put the peak
    // where it was measured, and would be stretched to over 1.4 of optimal
    // length at full extension, where the model's passive forces would then
    // be several times the 1.2 N·m measured; as built, the model's passive
    // flexion moment at full extension is 1.2 N·m.
    let (mean, sd, _, _) = peak("wrist flexors")?;
    let at_measured_peak = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", 40.0)])?;
    let (found, _) = strength(&arm, "wrist_flexion", &at_measured_peak)?;
    println!(
        "flexion at 40° of flexion: {found:.1} N·m | the men's own peaks {mean} ({sd}), shown \
         only (the measured comparison is the mean curve's, below)"
    );
    // The flexion peak itself is checked against the measurement at the end
    // of this test (tissue round 14).
    let full_extension = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", -79.0)])?;
    let (passive_flexion, _) = passive(&arm, "wrist_flexion", &full_extension)?;
    println!("passive flexion moment at full extension: {passive_flexion:.1} N·m | 1.2 measured");
    assert!((0.8..=2.0).contains(&passive_flexion));
    // The flexion peak against the measurement (restored in tissue round 14
    // at the owner's direction; checked last so that it hides none of the
    // checks above). The ten men's mean flexion moment peaked at 40° of
    // flexion (delp1996, abstract); the model's peak must lie within one
    // 10° step of it and within one standard deviation of their peak, as
    // extension is held. FAILING, a measured disagreement until its cause
    // is fixed: the model's flexion moment rises as the wrist extends, to
    // 19.3 N·m at 50° of extension (+1.9 SD), because its flexors are near
    // optimal length with the wrist straight and their leverage hardly
    // changes with angle (see the flexion comment above). The line-model
    // round wrist-hand had re-baselined these checks to the model's own
    // peak (40–60° of extension, 1.5–2.5 SD); they are not to be loosened
    // to fit the model.
    assert!(
        (30.0..=50.0).contains(&at_flexion),
        "the model's flexion peak is at {at_flexion}° (measured: 40° of flexion)"
    );
    assert!(deviations[0].abs() < 1.0, "flexion {deviations:?}");
    Ok(())
}

/// Student's t at 97.5 per cent with nine degrees of freedom: Delp's ten
/// men's 95 per cent confidence interval is the mean ± t SD / √10.
const T_975_DF9: f64 = 2.262;

#[test]
fn wrist_flexion_moment_at_40_degrees_compared_with_the_ten_men_s_mean() -> TestResult {
    // Delp, Grierson & Buchanan (1996), like for like (carpus round 5). The
    // model is one average man, so at a wrist angle it is compared with the
    // ten men's mean moment at that angle: the ensemble average of their
    // curves (Fig. 2; Methods, p. 1372: the moment curves were "ensemble
    // averaged to obtain the average flexion and extension moment curve").
    // The average flexion moment was greatest at 40° of flexion, 11.1 N·m
    // (Results, p. 1372). The 12.2 N·m (SD 3.7) the wrist strength test
    // compared before is the mean of each man's own peak, reached anywhere
    // between 0° and 70° of flexion; it is not the mean moment at 40°, and
    // it lies above it.
    //
    // The spread at 40°: Fig. 2's 95 per cent confidence interval, read from
    // the page image as 8.49-13.73 N·m, is the mean ± t SD / √10 with t of
    // nine degrees of freedom, so SD = 3.66 N·m (derived; with 1.96 in place
    // of t it would be 4.23). The window is the old check's, within one
    // standard deviation.
    //
    // The posture is Delp's for flexion: shoulder abducted 90° (no wrist
    // muscle crosses the shoulder), elbow 90°, wrist at 0° of deviation,
    // forearm "held in 90° of supination" from Delp's 0°, the palm parallel
    // to the ground: thumb up, the model's 0° (R30a: palm down is Delp's
    // 0°, since 90° of supination from palm up is out of range). The muscles
    // are driven as `Protocol::Delp1996FlexionExtension` says. Delp held the
    // interphalangeal joints flexed with rubber bands; the hand is one rigid
    // body here with the fingers as the atlas draws them, so that is not
    // matched (reports/carpus-round5.md).
    let arm = common::variant::arm(Tendon::Rigid)?;
    let curve = measurements("c_delp1996_fig2_flexion_moment_by_wrist_angle.csv")?;
    let index = arm.coordinate("wrist_flexion").ok_or("no wrist flexion")?;
    let [extended, flexed] = arm.coordinates[index].range.map(f64::to_degrees);
    let model = |angle: f64| -> Result<f64, Box<dyn Error>> {
        let q = pose(
            &arm,
            &[
                ("elbow_flexion", 90.0),
                ("forearm_pronation", 0.0),
                ("wrist_deviation", 0.0),
                ("wrist_flexion", angle),
            ],
        )?;
        Ok(strength_as(
            &arm,
            "wrist_flexion",
            &q,
            Protocol::Delp1996FlexionExtension,
        )?
        .0)
    };
    println!("wrist flexion angle: model N·m | the ten men's mean (Fig. 2) | men");
    for found in &curve {
        let angle = number(found, "wrist_angle_deg")?;
        let inside = angle.clamp(extended, flexed);
        println!(
            "{angle:.0}°: {:.1}{} | {:.1} | {}",
            model(inside)?,
            if (inside - angle).abs() < 1e-9 {
                String::new()
            } else {
                format!(" (at the model's limit, {inside:.0}°)")
            },
            number(found, "moment_mean_Nm")?,
            found.get("n_subjects").map_or("", String::as_str)
        );
    }
    let at_40 = curve
        .iter()
        .find(|row| row.get("wrist_angle_deg").map(String::as_str) == Some("40"))
        .ok_or("no 40° row")?;
    let mean = number(at_40, "moment_mean_Nm")?;
    let (low, high) = (
        number(at_40, "ci95_low_Nm")?,
        number(at_40, "ci95_high_Nm")?,
    );
    let men = number(at_40, "n_subjects")?;
    let sd = (high - low) / 2.0 * men.sqrt() / T_975_DF9;
    let found = model(40.0)?;
    let z = (found - mean) / sd;
    println!(
        "flexion at 40° of flexion: model {found:.2} N·m | the men's mean {mean} (SD {sd:.2}, from \
         the 95 per cent interval {low}-{high}) | {z:+.2} SD"
    );
    assert!((sd - 3.66).abs() < 0.01, "SD {sd:.3}");
    assert!(z.abs() < 1.0, "{found:.1} N·m at 40°, {z:+.2} SD");
    Ok(())
}

#[test]
fn wrist_deviation_strength_compared_with_delp_1996_in_its_posture() -> TestResult {
    // Delp, Grierson & Buchanan (1996), like for like (R30a section 4.3;
    // carpus round 5). The deviation trials were made "in neutral
    // pronation-supination", Delp's 0°, with "the volar surface of the
    // hand ... parallel to the ground" (p. 1371): palm down, about 90°
    // pronated from thumb up (judged by R30a, since the flexion trials' "90°
    // of supination" from palm up would be out of range). The model's
    // forearm stops at 76.9° of pronation (`cdc-normal-rom`), 13° short; it
    // is put there (judged), and palm up (its supination limit) is printed
    // as the other reading. Delp measured at three wrist angles only, the
    // wrist at 0° of flexion: neutral and each man's limits, on average 29°
    // radial and 35° ulnar (Table 1). The model's range ends at 24° radial,
    // where it is put (judged). The fingers were free; the muscles are
    // driven as `Protocol::Delp1996Deviation` says.
    //
    // The checks: the greatest of the model's three moments each way
    // against the mean of each man's greatest of his three (ulnar 9.5, SD
    // 2.2; radial 11, SD 2), with the windows the thumb-up sweep had (one
    // standard deviation for ulnar, one and a half for radial); and the
    // model's ulnar moment at the neutral wrist against the ten men's mean
    // there (Table 1, 9.1 N·m; no SD is printed, so the peak's 2.2 is taken,
    // judged), within one.
    let arm = common::variant::arm(Tendon::Rigid)?;
    let table = measurements("c_delp1996_wrist_isometric_moments.csv")?;
    let value = |quantity: &str, position: &str, group: &str, column: &str| {
        delp_value(&table, quantity, position, group, column)
    };
    let angles = delp_deviation_angles(&arm)?;
    let forearm = arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm coordinate")?;
    let [supinated, pronated] = arm.coordinates[forearm].range.map(f64::to_degrees);
    let mut results = Vec::new();
    for (label, pronation) in [
        ("palm down (the test)", pronated),
        ("palm up (the other reading)", supinated),
        ("thumb up (the earlier test's posture)", 0.0),
    ] {
        let found = delp_deviation_moments(&arm, pronation, &angles)?;
        println!("forearm {label}, {pronation:.1}° of pronation:");
        println!("  wrist: model ulnar | measured mean (range); model radial | measured");
        for ((position, angle), (ulnar, radial)) in angles.iter().zip(&found) {
            let measured = |group: &str| -> Result<String, Box<dyn Error>> {
                Ok(format!(
                    "{} ({}-{})",
                    value(
                        "maximum isometric moment",
                        position,
                        group,
                        "moment_mean_Nm"
                    )?,
                    value("maximum isometric moment", position, group, "moment_min_Nm")?,
                    value("maximum isometric moment", position, group, "moment_max_Nm")?
                ))
            };
            println!(
                "  {position} ({angle:.0}°): {ulnar:.2} | {}; {radial:.2} | {}",
                measured("ulnar deviators")?,
                measured("radial deviators")?
            );
        }
        results.push(found);
    }
    let found = &results[0];
    let greatest_ulnar = found.iter().map(|(ulnar, _)| *ulnar).fold(0.0, f64::max);
    let greatest_radial = found.iter().map(|(_, radial)| *radial).fold(0.0, f64::max);
    let neutral_ulnar = found[1].0;
    let peak = |group: &str| -> Result<(f64, f64), Box<dyn Error>> {
        Ok((
            value(
                "peak maximum isometric moment",
                "over radial-ulnar",
                group,
                "moment_mean_Nm",
            )?,
            value(
                "peak maximum isometric moment",
                "over radial-ulnar",
                group,
                "moment_sd_Nm",
            )?,
        ))
    };
    let (ulnar_mean, ulnar_sd) = peak("ulnar deviators")?;
    let (radial_mean, radial_sd) = peak("radial deviators")?;
    let neutral_mean = value(
        "maximum isometric moment",
        "neutral",
        "ulnar deviators",
        "moment_mean_Nm",
    )?;
    let z_ulnar = (greatest_ulnar - ulnar_mean) / ulnar_sd;
    let z_radial = (greatest_radial - radial_mean) / radial_sd;
    let z_neutral = (neutral_ulnar - neutral_mean) / ulnar_sd;
    println!(
        "palm down: greatest ulnar {greatest_ulnar:.2} N·m | {ulnar_mean} ({ulnar_sd}) | \
         {z_ulnar:+.2} SD; greatest radial {greatest_radial:.2} | {radial_mean} ({radial_sd}) | \
         {z_radial:+.2} SD; ulnar at the neutral wrist {neutral_ulnar:.2} | {neutral_mean} \
         ({ulnar_sd}, judged) | {z_neutral:+.2} SD"
    );
    assert!(z_ulnar.abs() < 1.0, "ulnar {z_ulnar:+.2} SD");
    assert!(z_neutral.abs() < 1.0, "ulnar at neutral {z_neutral:+.2} SD");
    assert!(z_radial.abs() < 1.5, "radial {z_radial:+.2} SD");
    Ok(())
}

/// A value of `delp1996`'s table: the first row whose quantity and wrist
/// position start as given, for the muscle group.
fn delp_value(
    table: &[HashMap<String, String>],
    quantity: &str,
    position: &str,
    group: &str,
    column: &str,
) -> Result<f64, Box<dyn Error>> {
    let found = table
        .iter()
        .find(|row| {
            row.get("quantity").is_some_and(|q| q.starts_with(quantity))
                && row
                    .get("wrist_position")
                    .is_some_and(|p| p.starts_with(position))
                && row.get("muscle_group").map(String::as_str) == Some(group)
        })
        .ok_or_else(|| format!("no {quantity} at {position} for {group}"))?;
    number(found, column)
}

/// `delp1996`'s three wrist positions for deviation (Table 1): full
/// radial, neutral and full ulnar deviation, at the ten men's mean limits
/// (29° radial, 35° ulnar) inside the model's range (it ends at 24°
/// radial; judged).
fn delp_deviation_angles(arm: &Arm) -> Result<[(&'static str, f64); 3], Box<dyn Error>> {
    let deviation = arm
        .coordinate("wrist_deviation")
        .ok_or("no deviation coordinate")?;
    let [radial_limit, ulnar_limit] = arm.coordinates[deviation].range.map(f64::to_degrees);
    Ok([
        ("full radial", (-29.0_f64).max(radial_limit)),
        ("neutral", 0.0),
        ("full ulnar", 35.0_f64.min(ulnar_limit)),
    ])
}

/// The model's ulnar and radial moments (N·m, both positive when they pull
/// their way) at `delp1996`'s deviation posture: elbow 90°, the forearm at
/// `pronation` degrees, the wrist at 0° of flexion and at each angle, the
/// muscles driven as `Protocol::Delp1996Deviation` says.
fn delp_deviation_moments(
    arm: &Arm,
    pronation: f64,
    angles: &[(&str, f64)],
) -> Result<Vec<(f64, f64)>, Box<dyn Error>> {
    angles
        .iter()
        .map(|(_, angle)| {
            let q = pose(
                arm,
                &[
                    ("elbow_flexion", 90.0),
                    ("forearm_pronation", pronation),
                    ("wrist_flexion", 0.0),
                    ("wrist_deviation", *angle),
                ],
            )?;
            strength_as(arm, "wrist_deviation", &q, Protocol::Delp1996Deviation)
        })
        .collect()
}

#[test]
fn wrist_deviation_moments_at_delp_1996_s_three_positions_lie_in_the_ten_men_s_ranges() -> TestResult
{
    // Delp, Grierson & Buchanan (1996), Table 1, like for like (carpus round
    // 5): the ten men's moments at each of the three wrist positions they
    // were measured at, each way, in the posture of
    // `wrist_deviation_strength_compared_with_delp_1996_in_its_posture`
    // (palm down at the model's pronation limit, judged; the wrist at 0° of
    // flexion; Delp's mean limits inside the model's range). Table 1 prints
    // each mean with the least and greatest of the ten men and no SD, so the
    // model, one average man, is asked to lie within the ten men's range at
    // each of the six (no window is judged). The full-ulnar row of the ulnar
    // deviators is printed with its mean (2.8) below its least value (2.3);
    // the range is taken as printed. The model's moments at 30° and 40° of
    // ulnar deviation (the ten men's limits ran from 30° to 40°) are printed
    // beside it.
    let arm = common::variant::arm(Tendon::Rigid)?;
    let table = measurements("c_delp1996_wrist_isometric_moments.csv")?;
    let angles = delp_deviation_angles(&arm)?;
    let forearm = arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm coordinate")?;
    let pronated = arm.coordinates[forearm].range[1].to_degrees();
    let found = delp_deviation_moments(&arm, pronated, &angles)?;
    println!("position, group: model N·m | measured mean (least-greatest) | inside");
    let mut outside = Vec::new();
    for ((position, angle), (ulnar, radial)) in angles.iter().zip(&found) {
        for (group, model) in [("ulnar deviators", ulnar), ("radial deviators", radial)] {
            let read = |column: &str| {
                delp_value(&table, "maximum isometric moment", position, group, column)
            };
            let (mean, least, greatest) = (
                read("moment_mean_Nm")?,
                read("moment_min_Nm")?,
                read("moment_max_Nm")?,
            );
            let inside = (least..=greatest).contains(model);
            println!(
                "{position} ({angle:.0}°), {group}: {model:.2} | {mean} ({least}-{greatest}) | {}",
                if inside { "yes" } else { "NO" }
            );
            if !inside {
                outside.push(format!("{group} at {position}: {model:.2} N·m"));
            }
        }
    }
    let beside =
        delp_deviation_moments(&arm, pronated, &[("30° ulnar", 30.0), ("40° ulnar", 40.0)])?;
    for ((label, _), (ulnar, radial)) in [("30° ulnar", 30.0), ("40° ulnar", 40.0)]
        .iter()
        .zip(&beside)
    {
        println!("beside, at {label}: ulnar {ulnar:.2}, radial {radial:.2} N·m");
    }
    assert!(
        outside.is_empty(),
        "outside the ten men's range: {outside:?}"
    );
    Ok(())
}

#[test]
fn wrist_strength_compared_with_each_man_of_holzbaur_2007() -> TestResult {
    // Holzbaur et al. (2007), table 1: the wrist flexion and extension
    // moments of five men with the wrist straight, the forearm pronated and
    // the elbow at 90°, each with his height and body mass. The model is
    // scaled to each man in turn.
    let men = measurements("c_holzbaur2007mom_table1_max_isometric_moments.csv")?;
    let (mut flexion_ratios, mut extension_ratios) = (Vec::new(), Vec::new());
    println!("man: model flexion | measured | ratio; model extension | measured | ratio (N·m)");
    for man in men.iter().filter(|row| {
        row.get("sex").map(String::as_str) == Some("male")
            && row.get("statistic").map(String::as_str) == Some("individual")
    }) {
        let scaled = scaled_atlas(number(man, "height_m")?, number(man, "body_mass_kg")?)?;
        let q = pose(
            &scaled,
            &[("elbow_flexion", 90.0), ("forearm_pronation", 70.0)],
        )?;
        // The hand's task is not recorded; a handle gripped, as the Biodex
        // wrist attachment has one (judgement), with seo2008's preferred
        // grip (muscle refit round).
        let (model_flexion, model_extension) =
            strength_as(&scaled, "wrist_flexion", &q, Protocol::HandleGripped)?;
        let (measured_flexion, measured_extension) = (
            number(man, "wrist_flexion_moment_Nm")?,
            number(man, "wrist_extension_moment_Nm")?,
        );
        println!(
            "{}: {model_flexion:.1} | {measured_flexion} | {:.2}; {model_extension:.1} | {measured_extension} | {:.2}",
            man.get("subject").map_or("", String::as_str),
            model_flexion / measured_flexion,
            model_extension / measured_extension
        );
        flexion_ratios.push(model_flexion / measured_flexion);
        extension_ratios.push(model_extension / measured_extension);
    }
    let mean = |ratios: &[f64]| ratios.iter().sum::<f64>() / ratios.len() as f64;
    let (flexion, extension) = (mean(&flexion_ratios), mean(&extension_ratios));
    println!("mean ratio of model to measured: flexion {flexion:.2}, extension {extension:.2}");
    // In flexion the model holds about what these men did: 1.01 of it on
    // average with fibre lengths left unchanged by scaling (owner's ruling of
    // 2026-11-17), 0.98 when they were scaled with stature.
    assert!((0.9..=1.1).contains(&flexion), "flexion {flexion:.2}");
    // In extension it holds little more than half, although it matches the
    // ten men of the other study above: these five were twice as strong in
    // wrist extension as those ten (14.0 against 7.1 N·m). The test holds
    // the model to this known shortfall so that a change is noticed.
    assert!(
        (0.45..=0.7).contains(&extension),
        "extension {extension:.2}"
    );
    Ok(())
}

#[test]
fn wrist_strength_compared_with_every_isometric_study_of_men() -> TestResult {
    // Every registered isometric measurement of men's wrist strength with
    // the wrist at a stated angle, each against the model in that study's
    // posture (I47 fix round): yoshii2015, seo2008, ikeda2025 and, from the
    // review napper2023, ladelfa2015 and plewa2016 (second-hand; their
    // wrist, elbow and shoulder postures are not stated there, and the
    // model is put at the wrist's neutral and the elbow at 90°), with
    // decostre2015's men of 20 to 29 (right side; the model scaled to their
    // stature and mass). The other studies give no men's stature and mass,
    // so the model is not scaled for them. delp1996 is compared in the test
    // above, at its peaks over the range.
    let atlas = common::variant::arm(Tendon::Rigid)?;
    // (study, direction, n, measured mean, SD, model).
    let mut compared: Vec<(String, String, f64, f64, f64, f64)> = Vec::new();
    let forearm = |text: &str| -> f64 {
        if text.contains("semi-prone") {
            // Halfway between neutral and the pronated 70° used below.
            35.0
        } else if text.contains("prona") {
            70.0
        } else if text.contains("supina") {
            -75.0
        } else {
            0.0
        }
    };
    for file in [
        "c_yoshii2015_text_wrist_torque_by_forearm_rotation.csv",
        "c_seo2008_wrist_strength_by_sex_and_grip.csv",
        "c_ikeda2025_text_wrist_maximum_torque.csv",
        "c_napper2023_tables3_6_ladelfa_plewa_wrist_strength.csv",
    ] {
        for found in measurements(file)?.iter().filter(|row| {
            row.get("sex").map(String::as_str) == Some("male")
                && row.get("contraction").map(String::as_str) == Some("isometric")
        }) {
            let text = |column: &str| found.get(column).cloned().unwrap_or_default();
            let wrist = number(found, "wrist_angle_deg").unwrap_or(0.0);
            let elbow = number(found, "elbow_flexion_deg").unwrap_or(90.0);
            let direction = text("direction");
            let (coordinate, angle) = if direction.contains("deviation") {
                ("wrist_deviation", wrist)
            } else {
                ("wrist_flexion", wrist)
            };
            let q = pose(
                &atlas,
                &[
                    ("elbow_flexion", elbow),
                    ("forearm_pronation", forearm(&text("forearm"))),
                    (coordinate, angle),
                ],
            )?;
            // Each study's hand (muscle refit round, R19c): seo2008 at its
            // preferred grip (the men's grip level is not stated), the
            // others a handle gripped; a deviation with the fingers'
            // muscles as delp1996's (judgement for a gripped handle).
            let protocol = if coordinate == "wrist_deviation" {
                Protocol::Delp1996Deviation
            } else if file.starts_with("c_seo2008") {
                Protocol::Seo2008(SeoGrip::Preferred)
            } else {
                Protocol::HandleGripped
            };
            let (positive, negative) = strength_as(&atlas, coordinate, &q, protocol)?;
            let model = match direction.as_str() {
                "flexion" | "ulnar deviation" => positive,
                _ => negative,
            };
            compared.push((
                format!("{} ({})", text("study"), text("forearm")),
                direction,
                number(found, "n_subjects")?,
                number(found, "moment_mean_Nm")?,
                number(found, "moment_sd_Nm")?,
                model,
            ));
        }
    }
    let decostre = measurements("c_decostre2015_table1_wrist_torque_by_age_sex.csv")?;
    for found in decostre.iter().filter(|row| {
        row.get("age_band_yr").map(String::as_str) == Some("20-29")
            && row.get("sex").map(String::as_str) == Some("male")
            && row.get("side").map(String::as_str) == Some("right")
    }) {
        let arm = scaled_atlas(
            number(found, "height_mean_m")?,
            number(found, "body_mass_mean_kg")?,
        )?;
        // Elbow 60°, shoulder abducted and flexed 30°, forearm neutral.
        let q = pose(
            &arm,
            &[
                ("elbow_flexion", 60.0),
                ("shoulder_abduction", 30.0),
                ("shoulder_flexion", 30.0),
            ],
        )?;
        let (flexion, extension) = strength_as(&arm, "wrist_flexion", &q, Protocol::Decostre2015)?;
        let direction = found.get("direction").cloned().unwrap_or_default();
        let model = if direction == "flexion" {
            flexion
        } else {
            extension
        };
        compared.push((
            "decostre2015 (men of 20-29, right)".to_string(),
            direction,
            number(found, "n")?,
            number(found, "wrist_torque_mean_Nm")?,
            number(found, "wrist_torque_sd_Nm")?,
            model,
        ));
    }
    println!("study: direction model N·m | measured mean (SD), n | difference in SDs");
    for (study, direction, n, mean, sd, model) in &compared {
        println!(
            "{study}: {direction} {model:.1} | {mean} ({sd}), {n} | {:+.1}",
            (model - mean) / sd
        );
    }
    // The mean difference over the studies, each weighted by its number of
    // men (a study with two forearm positions counts each half).
    // plewa2016's flexion and extension (4.1 and 3.0 N·m) are a third to a
    // half of every other study's, for a posture the review does not state
    // (the study tested 18), so they are shown but not weighted; its
    // deviations, of the size of ladelfa2015's, are.
    let weighted = |direction: &str| -> f64 {
        let rows: Vec<_> = compared
            .iter()
            .filter(|row| row.1 == direction)
            .filter(|row| !row.0.starts_with("plewa2016") || row.1.contains("deviation"))
            .collect();
        let weight = |row: &&(String, String, f64, f64, f64, f64)| -> f64 {
            let same = rows
                .iter()
                .filter(|other| other.0.split(' ').next() == row.0.split(' ').next())
                .count();
            row.2 / same as f64
        };
        let total: f64 = rows.iter().map(weight).sum();
        rows.iter()
            .map(|row| weight(row) * (row.5 - row.3) / row.4)
            .sum::<f64>()
            / total
    };
    let (extension, flexion, ulnar, radial) = (
        weighted("extension"),
        weighted("flexion"),
        weighted("ulnar deviation"),
        weighted("radial deviation"),
    );
    println!(
        "weighted mean difference in SDs: extension {extension:+.2}, flexion {flexion:+.2}, \
         ulnar deviation {ulnar:+.2}, radial deviation {radial:+.2}"
    );
    // Extension with the wrist straight or a little extended is about what
    // these men did, on average (−0.55 SD; +0.05 before the line-model round
    // wrist-hand held the extensor tendons under their retinaculum, which
    // took the leverage they gained by bowstringing; register finding
    // wrist-strength-across-studies).
    assert!(extension.abs() < 1.0, "extension {extension:+.2}");
    // With every muscle fully active, flexion and ulnar deviation were
    // above every one of these studies (+2.5 and +5.5 SD on average), and
    // windows here held that excess so that a change was noticed. With
    // each study's hand and co-contraction (muscle refit round) the
    // comparison is the measured one, within one standard deviation on
    // average, as extension's, in every direction.
    assert!(flexion.abs() < 1.0, "flexion {flexion:+.2}");
    assert!(ulnar.abs() < 1.0, "ulnar deviation {ulnar:+.2}");
    assert!(radial.abs() < 1.0, "radial deviation {radial:+.2}");
    Ok(())
}

#[test]
fn fibre_lengths_stay_within_reach_over_the_ranges_of_motion() -> TestResult {
    // Every forearm, wrist and hand muscle's fibres, with the tendon at
    // slack length, on a grid of five values of each joint the muscle
    // crosses.
    let arm = common::variant::arm(Tendon::Rigid)?;
    let mut outside: HashMap<&str, (f64, f64)> = HashMap::new();
    println!("muscle: shortest to longest fibre length over optimal");
    for (index, muscle) in arm.model.muscles().iter().enumerate() {
        let coordinates = crossed(&arm, index);
        // The muscles that reach the shoulder are examined with it.
        if coordinates
            .iter()
            .any(|&c| arm.coordinates[c].name.starts_with("shoulder"))
        {
            continue;
        }
        let (mut shortest, mut longest) = (f64::INFINITY, f64::NEG_INFINITY);
        for q in grid(&arm, &coordinates, 4) {
            let length = norm_fibre_length(&arm, &muscle.name, &q)?;
            shortest = shortest.min(length);
            longest = longest.max(length);
        }
        println!("{}: {shortest:.2} to {longest:.2}", muscle.name);
        if shortest < 0.4 || longest > 1.7 {
            outside.insert(muscle.name.as_str(), (shortest, longest));
        }
    }
    // The limits. Burkholder & Lieber (2001, Table 2 and Fig. 1;
    // burkholder2001, read in full in R26b) gathered 90 measured operating
    // ranges of vertebrate muscles: the least length in a range was 0.81
    // (SD 0.17) and the greatest 1.17 (0.21) of optimal, nine in ten of the
    // least within 0.50-1.10 and of the greatest within 0.92-1.67, and the
    // human extremes 0.38 and 1.67 of their 2.64 um (gastrocnemius and
    // semimembranosus): 0.37 and 1.63 of the model's 2.7 um. The check's 0.4
    // and 1.7 lie at those measured extremes, so a muscle outside them
    // shortens or stretches further than any measured muscle; they are not
    // changed (R26b, reports/r26b-pronator-fibre-range.md section 2).
    //
    // No muscle should leave the range. Two do, both two-joint flexors that
    // shorten most with the elbow fully flexed and the wrist fully flexed
    // and turned towards the thumb (FAILING, a measured disagreement):
    // flexor carpi radialis to 0.38 since R26a set its measured pooled 5.74
    // cm (was 6.3), and palmaris longus to 0.37 since carpus round 3
    // (register finding palmaris-longus-operating-range-unvalidated). Each
    // muscle's range is centred on optimal length by the rule for muscles
    // without a measurement of their own (the middle of the range at 1.00,
    // lower-limb evidence, ward2009), and its width is its path's travel
    // over the joints' ranges over its fibre length: flexor carpi radialis
    // travels 23.8 mm over the elbow's range, 38.9 mm over the wrist's
    // flexion (its moment arm 13.4 mm against 12.2, SD 2.1, measured by
    // garland2018) and 6.6 and 5.0 mm over deviation and rotation, 1.24 of
    // its fibre length between the extremes. Measured wrist flexors sit
    // longer than the rule puts them (flexor carpi ulnaris 2.84-4.16 um
    // during surgery, lieber1997fcu; palmaris longus 2.4-2.7 um, fleeter1985;
    // flexor carpi radialis strongest between the neutral and the flexed
    // wrist in living hands, caumes2019), which would raise the least length
    // but no measurement places flexor carpi radialis's or palmaris longus's
    // range in numbers (R26b section 2).
    //
    // Extensor carpi radialis longus shortened to 0.33-0.35 with the elbow
    // fully flexed and the wrist fully extended until R26a gave it its
    // measured pooled 8.93 cm (was 8.1). Before modelling round M-A extensor
    // carpi radialis brevis (to 0.27) and palmaris longus (0.34) left the
    // range as well: the round's operating lengths put them longer.
    let mut names: Vec<&str> = outside.keys().copied().collect();
    names.sort_unstable();
    // With the elbow at a right angle each of them stays in range.
    for &name in &names {
        let index = arm.muscle(name).ok_or("muscle missing")?;
        let wrist: Vec<usize> = crossed(&arm, index)
            .into_iter()
            .filter(|&c| arm.coordinates[c].name != "elbow_flexion")
            .collect();
        for mut q in grid(&arm, &wrist, 4) {
            q[arm.coordinate("elbow_flexion").ok_or("no elbow")?] = 90.0_f64.to_radians();
            let length = norm_fibre_length(&arm, name, &q)?;
            assert!((0.4..=1.7).contains(&length), "{name}: {length:.2}");
        }
    }
    assert!(names.is_empty(), "{outside:?}");
    Ok(())
}

#[test]
fn fibre_lengths_compared_with_measurements() -> TestResult {
    let arm = common::variant::arm(Tendon::Rigid)?;
    let lengths = measurements("h_sarcomere_lengths_in_situ.csv")?;
    let quantity = |start: &str, source: &str| -> Result<f64, Box<dyn Error>> {
        let found = lengths
            .iter()
            .find(|row| {
                row.get("quantity").is_some_and(|q| q.starts_with(start))
                    && row.get("source_id").map(String::as_str) == Some(source)
            })
            .ok_or_else(|| format!("no row `{start}` from {source}"))?;
        number(found, "value_printed")
    };
    // The sarcomere length the model's fibre lengths are normalised to,
    // 2.7 µm (the fibre-length tables'; lieber1994's filament lengths give
    // 2.80, and before modelling round M-A the forearm's operating lengths
    // were divided by that).
    let optimal = 2.7;
    assert!(
        (quantity("optimal sarcomere length of human muscle", "lieber1994")? - 2.8).abs() < 1e-9
    );

    // Extensor carpi radialis brevis. Since modelling round M-A its tendon
    // length puts, at the neutral wrist, the length measured there, pooled
    // by number: 3.49 µm in 13 patients with the elbow extended
    // (lieber1997acta) and the middle of 2.93 µm at 45° of extension and
    // 3.58 µm at 45° of flexion in 7 living adults (cromie2013). Lieber,
    // Loren & Fridén 1994: 2.6 µm with the wrist fully extended, 3.4 µm
    // fully flexed, 7.6 nm per degree; what is left to compare is how fast
    // the sarcomeres lengthen as the wrist flexes.
    let round3 = measurements("h_multi_sarcomere_and_latissimus_round3.csv")?;
    let passive = |condition: &str| -> Result<f64, Box<dyn Error>> {
        let found = round3
            .iter()
            .find(|row| {
                row.get("quantity").map(String::as_str) == Some("ECRB sarcomere length, passive")
                    && row
                        .get("condition")
                        .is_some_and(|c| c.starts_with(condition))
            })
            .ok_or_else(|| format!("no ECRB row at {condition}"))?;
        number(found, "value")
    };
    let surgical = number(
        round3
            .iter()
            .find(|row| {
                row.get("quantity").map(String::as_str)
                    == Some("ECRB sarcomere length, elbow fully extended")
            })
            .ok_or("no lieber1997acta row")?,
        "value",
    )?;
    let microendoscopy =
        (passive("wrist 45 deg extension")? + passive("wrist 45 deg flexion")?) / 2.0;
    let pooled = (surgical * 13.0 + microendoscopy * 7.0) / 20.0;
    let (extended, flexed, slope) = (
        quantity("ECRB sarcomere length, wrist fully EXTENDED", "lieber1994")?,
        quantity("ECRB sarcomere length, wrist fully FLEXED", "lieber1994")?,
        quantity("ECRB sarcomere length change per degree", "lieber1994")?,
    );
    let later_slope = quantity("ECRB sarcomere length change per degree", "lieber1997jeb")?;
    let sarcomere = |muscle: &str, wrist: f64| -> Result<f64, Box<dyn Error>> {
        Ok(optimal * norm_fibre_length(&arm, muscle, &pose(&arm, &[("wrist_flexion", wrist)])?)?)
    };
    let brevis = "extensor_carpi_radialis_brevis";
    let at_neutral = sarcomere(brevis, 0.0)?;
    // The specification states the ratio to two decimals (1.26).
    println!("ECRB at the neutral wrist: {at_neutral:.3} µm, pooled measurement {pooled:.3} µm");
    assert!((at_neutral - pooled).abs() < 0.015, "{at_neutral} µm");
    let half = (flexed - extended) / slope * 1e3 / 2.0;
    let model_slope = (sarcomere(brevis, half)? - sarcomere(brevis, -half)?) / (2.0 * half) * 1e3;
    println!(
        "ECRB: {:.2} µm at {:.0}° of extension, {:.2} µm at {:.0}° of flexion (measured {extended} \
         and {flexed} µm that far apart); {model_slope:.1} nm per degree (measured {slope} and \
         {later_slope})",
        sarcomere(brevis, -half)?,
        half,
        sarcomere(brevis, half)?,
        half
    );
    // Between the two measured rates, or within 1.5 nm per degree of one.
    assert!(
        (slope - 1.5..=later_slope + 1.5).contains(&model_slope),
        "{model_slope} nm per degree"
    );

    // Flexor carpi ulnaris (Lieber & Fridén 1997), five patients with radial
    // nerve palsy, elbow flexed 20°: 2.84 µm with the wrist flexed and 4.16
    // µm with it extended. Not used to place the fibres (see the
    // specification); the model's fibres are shorter throughout.
    let ulnaris = |wrist: f64| -> Result<f64, Box<dyn Error>> {
        let q = pose(&arm, &[("elbow_flexion", 20.0), ("wrist_flexion", wrist)])?;
        Ok(optimal * norm_fibre_length(&arm, "flexor_carpi_ulnaris", &q)?)
    };
    let (flexed, extended) = (
        quantity(
            "FCU sarcomere length before transfer, wrist FLEXED",
            "lieber1997fcu",
        )?,
        quantity(
            "FCU sarcomere length before transfer, wrist EXTENDED",
            "lieber1997fcu",
        )?,
    );
    println!(
        "FCU: {:.2} µm at 60° of flexion, {:.2} µm neutral, {:.2} µm at 60° of extension \
         (measured {flexed} µm flexed, {extended} µm extended, angles not given)",
        ulnaris(60.0)?,
        ulnaris(0.0)?,
        ulnaris(-60.0)?
    );
    assert!(ulnaris(60.0)? < flexed && ulnaris(-60.0)? < extended);
    // The measured change between the two postures, 1.32 µm, is what the
    // model gives over about 110° of wrist motion.
    let change = ulnaris(-55.0)? - ulnaris(55.0)?;
    assert!(
        ((extended - flexed) - change).abs() < 0.25,
        "{change} µm over 110°"
    );

    // Anconeus (Stevens et al. 2014, table 1): fascicle length by
    // ultrasound in ten men, muscle relaxed, at five elbow angles. The
    // model's optimal fibre length is the length measured at 90°, where its
    // fibres are put at that length; elsewhere it is compared.
    let fascicles = measurements("f_stevens2014_table1_anconeus_architecture.csv")?;
    println!("anconeus at elbow angle: model fascicle (mm) | measured mean (SD)");
    for found in &fascicles {
        let angle = number(found, "elbow_flexion_angle_orig")?;
        let (mean, sd) = (
            number(found, "fascicle_length_mean_m")?,
            number(found, "fascicle_length_sd_m")?,
        );
        let index = arm.muscle("anconeus").ok_or("no anconeus")?;
        let model = arm.model.muscles()[index].parameters.optimal_fiber_length
            * norm_fibre_length(&arm, "anconeus", &pose(&arm, &[("elbow_flexion", angle)])?)?;
        let deviations = (model - mean) / sd;
        println!(
            "{angle:.0}°: {:.1} | {:.0} ({:.0}) | {deviations:+.1} SD",
            model * 1e3,
            mean * 1e3,
            sd * 1e3
        );
        // Within one standard deviation from 90° of flexion upward. Towards
        // extension the model's fibres go on shortening, to 26 mm, while the
        // relaxed fascicles measured stop at about 38 mm: a relaxed muscle
        // goes slack rather than shorter, and the atlas puts the muscle's
        // origin 19 mm behind the elbow's axis, which gives it more
        // leverage near extension than a muscle with fibres this short can
        // follow.
        if angle >= 90.0 {
            assert!(deviations.abs() < 1.0, "at {angle}°: {deviations:+.1} SD");
        } else {
            assert!(
                (-2.0..0.0).contains(&deviations),
                "at {angle}°: {deviations:+.1} SD"
            );
        }
    }
    Ok(())
}

#[test]
fn fibre_properties_are_the_published_ones_and_peak_forces_come_from_atlas_volumes() -> TestResult {
    let arm = common::variant::arm(Tendon::Rigid)?;
    let published = measurements("b_holzbaur2005_table1_muscle_parameters.csv")?;
    // The model's specific tension, saul2015's method refitted to it in
    // modelling round M-A (`[specific_tension]` of the specification);
    // saul2015's own value is 50.8 N/cm².
    let spec = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models/arm/spec.toml"),
    )?;
    let tension: f64 = spec
        .split("[specific_tension]")
        .nth(1)
        .and_then(|rest| rest.lines().find_map(|line| line.strip_prefix("pa = ")))
        .ok_or("no specific tension in the specification")?
        .trim()
        .parse()?;
    // Fibre lengths and pennation angles that modelling round M-A derived
    // from all the registered measurements in place of the published
    // table's (models/arm/register/arm.toml): muscle, the published row it
    // replaces, fibre length (m) and pennation (degrees), each `None` where
    // the published value is kept.
    // R26a: the forearm's fibre lengths pooled over the sarcomere-normalised
    // cadaver series where a second multi-specimen series joins Lieber's
    // (finding forearm-fibre-length-series; tools/research/r26a); FDS and
    // FDP keep the published compartments' force-weighted pennation.
    // R26b: pronator teres by the same rule (tools/research/r26b), both
    // heads the whole muscle's 6.00 cm in place of one murray2000 specimen.
    let derived: [(&str, &str, Option<f64>, Option<f64>); 26] = [
        ("brachialis", "BRA", None, Some(9.0)),
        ("pronator_teres", "PT", Some(0.0600), None),
        ("pronator_teres_ulnar", "PT", Some(0.0600), None),
        ("extensor_carpi_ulnaris", "ECU", Some(0.0457), None),
        ("extensor_carpi_ulnaris_ulnar", "ECU", Some(0.0457), None),
        ("flexor_carpi_radialis", "FCR", Some(0.0574), None),
        (
            "flexor_digitorum_superficialis",
            "FDSM",
            Some(0.0845),
            Some(5.8),
        ),
        (
            "flexor_digitorum_superficialis_radial",
            "FDSM",
            Some(0.0845),
            Some(5.8),
        ),
        (
            "flexor_digitorum_profundus",
            "FDPL",
            Some(0.0844),
            Some(7.0),
        ),
        ("extensor_carpi_radialis_longus", "ECRL", Some(0.0893), None),
        ("extensor_carpi_radialis_brevis", "ECRB", Some(0.0605), None),
        ("extensor_pollicis_longus", "EPL", Some(0.0526), None),
        ("extensor_pollicis_brevis", "EPB", Some(0.037), None),
        ("abductor_pollicis_longus", "APL", Some(0.038), None),
        ("supraspinatus", "SUPRA", Some(0.055), Some(17.0)),
        // Shoulder round 3: infraspinatus and subscapularis as parts.
        ("infraspinatus_superior", "INFRA", None, Some(20.0)),
        ("infraspinatus_inferior", "INFRA", None, Some(20.0)),
        ("teres_minor", "TMIN", None, Some(22.0)),
        ("subscapularis_superior", "SUBSCAP", Some(0.062), Some(21.0)),
        ("subscapularis_middle", "SUBSCAP", Some(0.062), Some(21.0)),
        ("subscapularis_inferior", "SUBSCAP", Some(0.062), Some(21.0)),
        ("teres_major", "TMAJ", Some(0.109), None),
        ("triceps_lateral", "TRIlat", Some(0.090), None),
        // R14a2's derived 85 mm in place of the 114 mm the published table
        // copies from the lateral head (adopted in round P17).
        ("triceps_medial", "TRImed", Some(0.085), None),
        ("anconeus", "ANC", Some(0.044), Some(13.0)),
        ("biceps_long", "BIClong", None, None),
    ];
    let atlas = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/atlas/bodyparts3d/original/release4.0_isa_obj99");
    // The atlas volume of a muscle, from its path's note.
    let atlas_volume = |name: &str| -> Result<f64, Box<dyn Error>> {
        let muscle = arm
            .definition
            .muscles
            .iter()
            .find(|m| m.name == name)
            .ok_or_else(|| format!("no muscle {name}"))?;
        let note = &muscle
            .provenance
            .iter()
            .find(|entry| entry.of == "path")
            .ok_or("no path provenance")?
            .note;
        let file = note
            .strip_prefix("Atlas surface ")
            .and_then(|rest| rest.split('.').next())
            .ok_or("the path's note does not name the atlas surface")?;
        let text = std::fs::read_to_string(atlas.join(format!("{file}.obj")))?;
        Ok(parse_obj(&text)?.welded().signed_volume().abs() * 1e-9)
    };
    // Tissue round 14: the elbow flexors at holzbaur2007vol's measured
    // shares of the elbow set, the set keeping the atlas's total (triceps,
    // at its share already, is not scaled): each factor recomputed here
    // from the atlas surfaces and Table 2's volume fractions.
    let elbow_set: [(&str, &[&str]); 5] = [
        ("BIC", &["biceps_long", "biceps_short"]),
        ("BRA", &["brachialis"]),
        ("BRD", &["brachioradialis"]),
        ("PT", &["pronator_teres", "pronator_teres_ulnar"]),
        (
            "TRI",
            &["triceps_long", "triceps_lateral", "triceps_medial"],
        ),
    ];
    let fractions = measurements("b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv")?;
    let mut groups = Vec::new();
    for (row_name, members) in elbow_set {
        let volume = members
            .iter()
            .map(|name| atlas_volume(name))
            .sum::<Result<f64, _>>()?;
        let fraction = number(
            row(&fractions, "abbreviation", row_name)?,
            "volume_fraction_mean_frac",
        )?;
        groups.push((row_name, members, volume, fraction));
    }
    let set_volume: f64 = groups.iter().map(|g| g.2).sum();
    let set_fraction: f64 = groups.iter().map(|g| g.3).sum();
    // Line-model forearm share round: the eighteen forearm rows of the table
    // outside the elbow and shoulder sets each take their share of the set's
    // measured mean volumes, and the set's total is the atlas elbow set's
    // times the measured ratio of the forearm set's mean volumes to the
    // elbow set's (the owner's decision on R22b section 5.2). Flexor carpi
    // ulnaris, which took a pooled absolute volume (34.6 cm³) since carpus
    // round 2, is one of them. Heads of one row share its factor.
    let forearm_set: [(&str, &[&str]); 18] = [
        ("FCR", &["flexor_carpi_radialis"]),
        ("PL", &["palmaris_longus"]),
        (
            "FDS",
            &[
                "flexor_digitorum_superficialis",
                "flexor_digitorum_superficialis_radial",
            ],
        ),
        (
            "FCU",
            &["flexor_carpi_ulnaris", "flexor_carpi_ulnaris_ulnar"],
        ),
        ("FDP", &["flexor_digitorum_profundus"]),
        ("FPL", &["flexor_pollicis_longus"]),
        ("ECRL", &["extensor_carpi_radialis_longus"]),
        ("ECRB", &["extensor_carpi_radialis_brevis"]),
        ("EDC", &["extensor_digitorum"]),
        ("EDM", &["extensor_digiti_minimi"]),
        (
            "ECU",
            &["extensor_carpi_ulnaris", "extensor_carpi_ulnaris_ulnar"],
        ),
        ("ANC", &["anconeus"]),
        ("APL", &["abductor_pollicis_longus"]),
        ("EPB", &["extensor_pollicis_brevis"]),
        ("EPL", &["extensor_pollicis_longus"]),
        ("EIP", &["extensor_indicis"]),
        ("SUP", &["supinator"]),
        ("PQ", &["pronator_quadratus"]),
    ];
    let mean_volume = |row_name: &str| -> Result<f64, Box<dyn Error>> {
        number(row(&fractions, "abbreviation", row_name)?, "volume_mean_m3")
    };
    let mut forearm = Vec::new();
    for (row_name, members) in forearm_set {
        let volume = members
            .iter()
            .map(|name| atlas_volume(name))
            .sum::<Result<f64, _>>()?;
        forearm.push((members, volume, mean_volume(row_name)?));
    }
    let elbow_mean = elbow_set
        .iter()
        .map(|(row_name, _)| mean_volume(row_name))
        .sum::<Result<f64, _>>()?;
    let forearm_mean: f64 = forearm.iter().map(|g| g.2).sum();
    let forearm_total = set_volume * forearm_mean / elbow_mean;
    // Shoulder round 3: the shoulder set likewise, every row scaled. Each
    // row's surface is counted once (the first member); the parts of one
    // surface share its factor.
    let shoulder_set: [(&str, &[&str]); 8] = [
        (
            "DELT",
            &["deltoid_clavicular", "deltoid_acromial", "deltoid_spinal"],
        ),
        ("SUPRA", &["supraspinatus"]),
        ("INFRA", &["infraspinatus_superior"]),
        ("TMIN", &["teres_minor"]),
        ("SUBSCAP", &["subscapularis_superior"]),
        ("TMAJ", &["teres_major"]),
        (
            "PEC",
            &[
                "pectoralis_major_clavicular",
                "pectoralis_major_sternocostal",
                "pectoralis_major_abdominal",
            ],
        ),
        ("CORACO", &["coracobrachialis"]),
    ];
    let mut shoulder = Vec::new();
    for (row_name, members) in shoulder_set {
        let volume = members
            .iter()
            .map(|name| atlas_volume(name))
            .sum::<Result<f64, _>>()?;
        let fraction = number(
            row(&fractions, "abbreviation", row_name)?,
            "volume_fraction_mean_frac",
        )?;
        shoulder.push((row_name, volume, fraction));
    }
    let shoulder_volume: f64 = shoulder.iter().map(|g| g.1).sum();
    let shoulder_fraction: f64 = shoulder.iter().map(|g| g.2).sum();
    let row_of = |name: &str| -> Option<String> {
        arm.definition
            .muscles
            .iter()
            .find(|m| m.name == name)
            .and_then(|m| {
                m.provenance
                    .iter()
                    .find(|entry| entry.of == "peak_force: size")
                    .map(|entry| entry.note.clone())
            })
    };
    let size_factor = |name: &str| -> f64 {
        if let Some(g) = forearm.iter().find(|g| g.0.contains(&name)) {
            return forearm_total * g.2 / forearm_mean / g.1;
        }
        if let Some(g) = groups.iter().find(|g| g.0 != "TRI" && g.1.contains(&name)) {
            return set_volume * g.3 / set_fraction / g.2;
        }
        // A shoulder muscle names its row in its size note.
        let note = row_of(name).unwrap_or_default();
        shoulder
            .iter()
            .find(|g| {
                note.contains(&format!("the {} row", g.0)) || note.contains(&format!("({}", g.0))
            })
            .map_or(1.0, |g| shoulder_volume * g.2 / shoulder_fraction / g.1)
    };
    // A part of a broad muscle takes 1/n of its surface's volume.
    let part_share = |name: &str| -> f64 {
        arm.definition
            .muscles
            .iter()
            .find(|m| m.name == name)
            .and_then(|m| {
                m.provenance
                    .iter()
                    .find(|e| e.of == "path, peak_force: part")
            })
            .and_then(|e| {
                e.note
                    .split(" of the atlas surface")
                    .next()
                    .and_then(|head| head.rsplit(' ').next())
                    .and_then(|n| n.parse::<f64>().ok())
            })
            .map_or(1.0, |n| 1.0 / n)
    };
    // Shoulder round 6: a part of a muscle drawn as several surfaces (the
    // deltoid) takes its measured share of the muscle's cross-section.
    let cross_section = |name: &str| -> f64 {
        arm.definition
            .muscles
            .iter()
            .find(|m| m.name == name)
            .and_then(|m| {
                m.provenance
                    .iter()
                    .find(|e| e.of == "peak_force: cross-section share")
            })
            .and_then(|e| {
                e.note
                    .strip_prefix("Cross-section factor ")
                    .and_then(|rest| rest.split(':').next())
                    .and_then(|n| n.parse::<f64>().ok())
            })
            .unwrap_or(1.0)
    };
    for muscle in &arm.definition.muscles {
        let note = |of: &str| {
            muscle
                .provenance
                .iter()
                .find(|entry| entry.of.starts_with(of))
                .ok_or_else(|| format!("{}: no provenance for {of}", muscle.name))
        };
        // Fibre length and pennation: one row of the published table, or
        // the mean of several weighted by their peak forces, except where
        // they were derived from all the measurements.
        let fibres = note("optimal_fibre_length")?;
        if let Some(&(_, abbreviation, length, pennation)) =
            derived.iter().find(|(name, ..)| *name == muscle.name)
        {
            let found = row(&published, "abbreviation", abbreviation)?;
            let (table_length, table_pennation) = (
                number(found, "optimal_fiber_length_m")?,
                number(found, "pennation_rad")?,
            );
            let wanted_length = length.unwrap_or(table_length);
            let wanted_pennation = pennation.map_or(table_pennation, f64::to_radians);
            assert!(
                (muscle.optimal_fibre_length - wanted_length).abs() < 5e-5,
                "{}: fibre length {} against {wanted_length}",
                muscle.name,
                muscle.optimal_fibre_length
            );
            assert!(
                (muscle.pennation - wanted_pennation).abs() < 1e-3,
                "{}: pennation {} against {wanted_pennation}",
                muscle.name,
                muscle.pennation
            );
            if length.is_some() {
                assert!(
                    (wanted_length - table_length).abs() > 1e-3,
                    "{}",
                    muscle.name
                );
            }
        } else if fibres.source == "holzbaur2005" {
            let rows = fibres
                .note
                .strip_prefix("Table 1, ")
                .ok_or("locator does not name the table")?;
            let names: Vec<&str> = rows
                .split(' ')
                .next()
                .unwrap_or_default()
                .split('+')
                .collect();
            let (mut force, mut length, mut pennation) = (0.0, 0.0, 0.0);
            for name in &names {
                let found = row(&published, "abbreviation", name)?;
                let weight = number(found, "peak_force_N")?;
                force += weight;
                length += weight * number(found, "optimal_fiber_length_m")?;
                pennation += weight * number(found, "pennation_rad")?;
            }
            let (length, pennation) = (length / force, pennation / force);
            // The specification states them to the table's precision.
            assert!(
                (muscle.optimal_fibre_length - length).abs() < 5e-5,
                "{}: fibre length {} against {length}",
                muscle.name,
                muscle.optimal_fibre_length
            );
            assert!(
                (muscle.pennation - pennation).abs() < 1e-3,
                "{}: pennation {} against {pennation}",
                muscle.name,
                muscle.pennation
            );
        }
        let path = note("path")?;
        // A muscle the atlas does not draw (latissimus dorsi) has the fibre
        // length of the model its path is borrowed from, and its peak force
        // from the whole muscle's volume measured in living adults
        // (holzbaur2007vol, 262.3 cm³), shared among the bundles as that
        // model's peak forces times fibre lengths are (modelling round M-A).
        if path.note.starts_with("Not from the atlas") {
            assert_eq!(path.source, "seth2019", "{}", muscle.name);
            let bundle = muscle
                .name
                .strip_prefix("latissimus_dorsi_")
                .ok_or("a borrowed muscle other than latissimus dorsi")?;
            let borrowed = measurements("h_latissimus_dorsi_seth2019.csv")?;
            let quantity = |what: &str| -> Result<f64, Box<dyn Error>> {
                number(
                    row(
                        &borrowed,
                        "quantity",
                        &format!("latissimus dorsi {bundle}: {what}"),
                    )?,
                    "si_value",
                )
            };
            let shares: Vec<f64> = ["superior", "middle", "inferior"]
                .iter()
                .map(|part| -> Result<f64, Box<dyn Error>> {
                    let of = |what: &str| -> Result<f64, Box<dyn Error>> {
                        number(
                            row(
                                &borrowed,
                                "quantity",
                                &format!("latissimus dorsi {part}: {what}"),
                            )?,
                            "si_value",
                        )
                    };
                    Ok(of("maximum isometric force")? * of("optimal fibre length")?)
                })
                .collect::<Result<_, _>>()?;
            let share = quantity("maximum isometric force")? * quantity("optimal fibre length")?
                / shares.iter().sum::<f64>();
            let volumes = measurements("b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv")?;
            let volume = number(row(&volumes, "abbreviation", "LAT")?, "volume_mean_m3")?;
            let expected = tension * share * volume / muscle.optimal_fibre_length;
            // The specification states the bundles' volumes to four figures.
            assert!(
                (muscle.peak_force - expected).abs() < 1e-3 * expected,
                "{}: peak force {} N against {expected} N",
                muscle.name,
                muscle.peak_force
            );
            assert_eq!(
                muscle.optimal_fibre_length,
                quantity("optimal fibre length")?
            );
            assert_eq!(muscle.pennation, quantity("pennation angle")?);
            continue;
        }
        // Peak force: specific tension times enclosed volume over optimal
        // fibre length.
        let file = path
            .note
            .strip_prefix("Atlas surface ")
            .and_then(|rest| rest.split('.').next())
            .ok_or("the path's note does not name the atlas surface")?;
        let text = std::fs::read_to_string(atlas.join(format!("{file}.obj")))?;
        // The atlas is in millimetres.
        let volume = parse_obj(&text)?.welded().signed_volume().abs() * 1e-9;
        let expected = tension
            * volume
            * size_factor(&muscle.name)
            * part_share(&muscle.name)
            * cross_section(&muscle.name)
            / muscle.optimal_fibre_length;
        // The specification states the size factors to four decimals.
        let tolerance = if size_factor(&muscle.name) == 1.0 {
            1e-6
        } else {
            1e-4
        };
        assert!(
            (muscle.peak_force - expected).abs() < tolerance * expected,
            "{}: peak force {} N against {expected} N",
            muscle.name,
            muscle.peak_force
        );
    }
    Ok(())
}
