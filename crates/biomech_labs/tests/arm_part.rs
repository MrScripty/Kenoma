//! The labs of the last part of the book, "The arm": what each muscle does
//! at one joint (`joint-levers`) and the arm made another person's size
//! (`fit-to-person`).
//!
//! Every number the two chapters quote about the model is held here, as
//! the lab shows it, so that a change to the model shows which sentence of
//! which chapter has to change with it. Expected values are worked out
//! independently from the model file with `biomech_arm`, or come from the
//! tables of published measurements in `reference/measurements`.

#![allow(clippy::indexing_slicing)] // see the biomech crate root

// The helpers the arm model's own tests use to read the measurement tables
// and to evaluate the model.
#[path = "../../biomech_arm/tests/common/mod.rs"]
mod common;
// Where a viewer would show each point and label of a scene.
mod layout;

use std::collections::BTreeSet;

use biomech::model::Tendon;
use biomech_arm::real_elbow::{ElbowDefinition, ATLAS_ELBOW_JSON};
use biomech_arm::strength::VOLUNTARY;
use biomech_arm::Arm;
use biomech_labs::view::{Camera, ControlKind, Frame, Item, PlotData};
use biomech_labs::{create, Lab};
use common::{
    measurements, number, peak_elbow_moment_arm, pose, row, scaled_atlas, strength_at,
    strength_at_the_ball_joint, TestResult,
};
use layout::{
    bounding_box, check_labels_fit, check_view_in, in_pixels, label_items, overlap, phone_view,
    view_of, PHONE_VIEW_WIDTHS, TYPICAL_LETTER_WIDTH,
};
use nalgebra::Vector3;

type Failure = Box<dyn std::error::Error>;

fn readout(frame: &Frame, label: &str) -> Result<f64, Failure> {
    frame
        .readouts
        .iter()
        .find(|readout| readout.label == label)
        .map(|readout| readout.value)
        .ok_or_else(|| format!("no readout `{label}`").into())
}

fn plot<'a>(frame: &'a Frame, name: &str) -> Result<&'a PlotData, Failure> {
    frame
        .plots
        .iter()
        .find(|plot| plot.name == name)
        .ok_or_else(|| format!("no plot `{name}`").into())
}

fn labels(frame: &Frame) -> Vec<&str> {
    frame
        .scene
        .iter()
        .filter_map(|item| match item {
            Item::Label { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// A number as the book's viewer prints a readout (`formatNumber` in
/// `book/src/labs/lab.js`), with the minus sign the chapters print.
fn shown(value: f64) -> String {
    let magnitude = value.abs();
    let decimals = if magnitude >= 100.0 {
        1
    } else if magnitude >= 10.0 {
        2
    } else {
        3
    };
    format!("{value:.decimals$}").replace('-', "−")
}

/// Asserts that a readout prints as the chapter quotes it.
fn quoted(frame: &Frame, label: &str, text: &str) -> TestResult {
    let value = readout(frame, label)?;
    assert_eq!(shown(value), text, "{label}: {value}");
    Ok(())
}

fn lab(name: &str, settings: &[(&str, f64)]) -> Result<Box<dyn Lab>, Failure> {
    let mut lab = create(name)?;
    for (control, value) in settings {
        lab.set(control, *value)?;
    }
    Ok(lab)
}

/// The index of a joint in the `joint-levers` choice: the arm's coordinates
/// in model order.
fn joint(name: &str) -> Result<f64, Failure> {
    let arm = Arm::atlas(Tendon::Rigid)?;
    let index = arm.coordinate(name).ok_or("no such coordinate")?;
    Ok(index as f64)
}

/// The text of a chapter of the book.
fn chapter(path: &str) -> Result<String, Failure> {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../book/src")
        .join(path);
    Ok(std::fs::read_to_string(file)?)
}

// ---------------------------------------------------------------------------
// The arm, piece by piece

/// Each muscle of the model and the paths it is drawn with, sorted as the
/// chapter sorts them: 10 paths that move the shoulder blade, 18 at the shoulder (infraspinatus in two parts
/// and subscapularis in three since shoulder round 3), 8 at the elbow, 4 turning
/// the forearm, 8 at the wrist and 10 for the fingers and thumb.
const MUSCLES: [(&str, &[&str]); 38] = [
    (
        "trapezius",
        &[
            "trapezius_descending",
            "trapezius_transverse",
            "trapezius_ascending",
        ],
    ),
    ("rhomboid minor", &["rhomboid_minor"]),
    ("rhomboid major", &["rhomboid_major"]),
    ("levator scapulae", &["levator_scapulae"]),
    (
        "serratus anterior",
        &[
            "serratus_anterior_superior",
            "serratus_anterior_middle",
            "serratus_anterior_inferior",
        ],
    ),
    ("pectoralis minor", &["pectoralis_minor"]),
    (
        "deltoid",
        &["deltoid_clavicular", "deltoid_acromial", "deltoid_spinal"],
    ),
    ("supraspinatus", &["supraspinatus"]),
    (
        "infraspinatus",
        &["infraspinatus_superior", "infraspinatus_inferior"],
    ),
    ("teres minor", &["teres_minor"]),
    (
        "subscapularis",
        &[
            "subscapularis_superior",
            "subscapularis_middle",
            "subscapularis_inferior",
        ],
    ),
    ("teres major", &["teres_major"]),
    (
        "pectoralis major",
        &[
            "pectoralis_major_clavicular",
            "pectoralis_major_sternocostal",
            "pectoralis_major_abdominal",
        ],
    ),
    (
        "latissimus dorsi",
        &[
            "latissimus_dorsi_superior",
            "latissimus_dorsi_middle",
            "latissimus_dorsi_inferior",
        ],
    ),
    ("coracobrachialis", &["coracobrachialis"]),
    ("biceps", &["biceps_long", "biceps_short"]),
    ("brachialis", &["brachialis"]),
    ("brachioradialis", &["brachioradialis"]),
    (
        "triceps",
        &["triceps_long", "triceps_lateral", "triceps_medial"],
    ),
    ("anconeus", &["anconeus"]),
    (
        "pronator teres",
        &["pronator_teres", "pronator_teres_ulnar"],
    ),
    ("pronator quadratus", &["pronator_quadratus"]),
    ("supinator", &["supinator"]),
    ("flexor carpi radialis", &["flexor_carpi_radialis"]),
    ("palmaris longus", &["palmaris_longus"]),
    (
        "flexor carpi ulnaris",
        &["flexor_carpi_ulnaris", "flexor_carpi_ulnaris_ulnar"],
    ),
    (
        "extensor carpi radialis longus",
        &["extensor_carpi_radialis_longus"],
    ),
    (
        "extensor carpi radialis brevis",
        &["extensor_carpi_radialis_brevis"],
    ),
    (
        "extensor carpi ulnaris",
        &["extensor_carpi_ulnaris", "extensor_carpi_ulnaris_ulnar"],
    ),
    (
        "flexor digitorum superficialis",
        &[
            "flexor_digitorum_superficialis",
            "flexor_digitorum_superficialis_radial",
        ],
    ),
    (
        "flexor digitorum profundus",
        &["flexor_digitorum_profundus"],
    ),
    ("flexor pollicis longus", &["flexor_pollicis_longus"]),
    ("extensor digitorum", &["extensor_digitorum"]),
    ("extensor digiti minimi", &["extensor_digiti_minimi"]),
    ("extensor indicis", &["extensor_indicis"]),
    ("extensor pollicis longus", &["extensor_pollicis_longus"]),
    ("extensor pollicis brevis", &["extensor_pollicis_brevis"]),
    ("abductor pollicis longus", &["abductor_pollicis_longus"]),
];

#[test]
fn the_model_has_the_bones_joints_muscles_and_ligaments_the_chapter_names() -> TestResult {
    let arm = Arm::atlas(Tendon::Rigid)?;
    // Five bodies in the file: scapula and clavicle, humerus, ulna, radius,
    // hand. The assembled arm splits the first into trunk, clavicle and scapula.
    let bodies: Vec<&str> = arm
        .definition
        .bodies
        .iter()
        .map(|body| body.name.as_str())
        .collect();
    assert_eq!(bodies.len(), 5, "{bodies:?}");
    assert_eq!(arm.coordinates.len(), 7);
    let hand = arm
        .definition
        .bodies
        .iter()
        .find(|body| body.name == "hand")
        .ok_or("no hand")?;
    assert_eq!(hand.meshes.len(), 27, "bone surfaces of the wrist and hand");
    // 38 muscles on 58 paths, every path in exactly one muscle.
    let paths: BTreeSet<&str> = arm
        .model
        .muscles()
        .iter()
        .map(|muscle| muscle.name.as_str())
        .collect();
    assert_eq!(paths.len(), 58);
    let listed: Vec<&str> = MUSCLES
        .iter()
        .flat_map(|(_, paths)| paths.iter().copied())
        .collect();
    assert_eq!(listed.len(), 58);
    assert_eq!(listed.iter().copied().collect::<BTreeSet<_>>(), paths);
    // Five ligament bundles at the real elbow, three medial and two lateral.
    let elbow: ElbowDefinition = serde_json::from_str(ATLAS_ELBOW_JSON)?;
    let names: Vec<&str> = elbow
        .ligaments
        .iter()
        .map(|ligament| ligament.name.as_str())
        .collect();
    assert_eq!(names.len(), 5, "{names:?}");
    assert_eq!(
        names.iter().filter(|name| name.starts_with("mcl")).count(),
        3
    );
    assert_eq!(
        names.iter().filter(|name| name.starts_with("lcl")).count(),
        2
    );
    Ok(())
}

#[test]
fn every_path_is_in_the_chapter_tables_with_the_models_fibre_length_and_force() -> TestResult {
    // Each table row is: path | bends round | optimal fibre length (cm) |
    // maximum isometric force (N). The path is named as the labs name it.
    let text = chapter("arm/anatomy.md")?;
    let arm = Arm::atlas(Tendon::Rigid)?;
    let mut found = BTreeSet::new();
    let mut per_section: Vec<(String, usize)> = Vec::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            per_section.push((heading.to_string(), 0));
            continue;
        }
        // The tables of paths are in the sections on the muscles.
        if !per_section
            .last()
            .is_some_and(|(heading, _)| heading.starts_with("Muscles that"))
        {
            continue;
        }
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let [_, name, _, length, force, _] = cells.as_slice() else {
            continue;
        };
        let Some(muscle) = arm
            .model
            .muscles()
            .iter()
            .find(|muscle| muscle.name.replace('_', " ") == *name)
        else {
            continue;
        };
        let parameters = &muscle.parameters;
        assert_eq!(
            *length,
            format!("{:.1}", 100.0 * parameters.optimal_fiber_length),
            "{name}: optimal fibre length"
        );
        assert_eq!(
            *force,
            format!("{:.0}", parameters.max_isometric_force),
            "{name}: maximum isometric force"
        );
        assert!(found.insert(muscle.name.clone()), "{name} is listed twice");
        if let Some(section) = per_section.last_mut() {
            section.1 += 1;
        }
    }
    assert_eq!(found.len(), arm.model.muscles().len(), "paths not listed");
    let counts: Vec<(&str, usize)> = per_section
        .iter()
        .filter(|(_, count)| *count > 0)
        .map(|(heading, count)| (heading.as_str(), *count))
        .collect();
    assert_eq!(
        counts,
        [
            // 18 since shoulder round 3 split infraspinatus and subscapularis
            // into Ackland's parts (re-counted in the cleanup pass of 2026-11-19).
            ("Muscles that move the shoulder blade", 10),
            ("Muscles that move the shoulder", 18),
            ("Muscles that bend and straighten the elbow", 8),
            ("Muscles that turn the forearm", 4),
            ("Muscles that move the wrist", 8),
            ("Muscles that move the fingers and thumb", 10),
        ]
    );
    Ok(())
}

#[test]
fn joint_levers_reproduces_the_worked_example() -> TestResult {
    // Elbow at 90°, every other joint at zero: each path fully active and
    // held still with its tendon at slack length.
    let frame = lab("joint-levers", &[])?.frame();
    assert!(frame.notice.is_empty(), "{}", frame.notice);
    for (path, moment_arm, force, torque) in [
        // Since modelling round M-A (before: biceps long 331.0 N and
        // 15.04 N·m, brachioradialis 229.8 and 11.82, brachialis 401.3 and
        // 10.77; both sides 64.12 and −29.26 N·m); the chapter is to follow.
        // Re-measured in the cleanup pass of 2026-11-19 (58.7 N/cm² since the
        // muscle refit round; before it 280.0 N and 12.72 N·m, 162.2 and
        // 8.341, 737.2 and 19.78, 496.0 and −10.81).
        // Re-pinned in the book pass 2026-11-28 (carpus round 3's
        // brachioradialis origin and the later re-seated forearm; before:
        // biceps long 45.45 mm, 323.5 N, 14.70 N·m; brachioradialis 51.43,
        // 187.6, 9.649; brachialis 26.84, 834.3, 22.39; triceps long
        // −21.79, 573.2, −12.49).
        // Re-pinned in Q1 (2026-11-29) after passive round M1 (the measured
        // operating lengths of biceps, triceps and brachioradialis and the
        // softer passive curve): before, biceps long 323.8 N and 14.76 N·m,
        // brachioradialis 194.5 and 14.31, brachialis 834.5 and 22.38,
        // triceps long 573.1 and −12.47; both sides 83.40 and −40.00 N·m.
        // Re-pinned in quotes lane Q2 (2026-11-30) after own-mesh stage 4b's
        // measured elbow attachments: before, biceps long 45.57 mm, 352.7 N
        // and 16.07 N·m; triceps long −21.76 mm, 571.8 N and −12.44 N·m;
        // both sides 83.36 and −38.30 N·m. The biceps inserts on the
        // measured footprint; triceps long's insertion no longer caps its
        // cylinder (24.5 mm, elbow round E1); ECRB, ECU and ED now extend
        // the elbow at 90° (`bernholt2020`'s origins), moving to the
        // negative side.
        ("biceps long", "46.68", "354.7", "16.56"), // 340.1, 15.88 before issue I54 (the long head led over the humeral head, its tendon set with the shoulder blade turning: 1.057 of optimal at 90°, was 0.912); 355.1, 16.58 before own-mesh stage 11 (the long head's measured scapular origin, `arm_origins`: its fibres at 0.912 of optimal at 90°, were 0.970); 377.0, 17.14 before tissue round 14
        ("brachioradialis", "73.59", "190.5", "14.02"), // 228.4, 11.74 before tissue round 14
        ("brachialis", "26.82", "825.2", "22.13"),  // 441.5, 11.85 before tissue round 14
        ("triceps long", "−19.92", "571.7", "−11.39"), // −19.80, 571.8, −11.32 before issue I55 (the shoulder blade at its measured rest); −19.70, −11.27 before own-mesh stage 11; −24.54, 570.3, −13.99 before elbow round E4 (the triceps on the olecranon, its lever falling with flexion)
    ] {
        quoted(&frame, &format!("{path}: moment arm"), moment_arm)?;
        quoted(&frame, &format!("{path}: force"), force)?;
        quoted(&frame, &format!("{path}: torque"), torque)?;
    }
    quoted(&frame, "Paths crossing the joint", "18.00")?;
    quoted(
        &frame,
        "Positive side: torque of all, fully active",
        "79.82", // 79.81 before issue I55; 79.50 before issue I54; 80.63 before own-mesh stage 11; 79.87 before elbow round E2 (ECRB bends the elbow at 90° from its footprint's proximal point); 83.36 before own-mesh stage 4b (re-pinned in quotes lane Q2); re-pinned in carpus round 7 (the pisiform turned as measured and re-seated on the Brown carpal database; flexor carpi ulnaris's tendon re-set) (83.37); 83.40 before passive round M1 (Q1); re-pinned by integration lane I1 (2026-11-28) after carpus round 4 (ECU held in its groove on the ulnar head, e4ee4249) (83.34); re-pinned after R26b's pronator teres fibres (book pass 2026-11-28) (83.71); Re-pinned again in the book pass 2026-11-28 after R26a's forearm fibre lengths (84.15; ECRL's force fell); re-pinned in the book pass 2026-11-28 (76.81 before); re-measured in the cleanup pass of 2026-11-19; 67.27 at 50.8 N/cm², 69.26 before tissue round 14
    )?;
    quoted(
        &frame,
        "Negative side: torque of all, fully active",
        "−36.12", // −36.05 before issue I55; −35.99 before own-mesh stage 11; −41.20 before elbow round E4 (the triceps on the olecranon: 19.7 to 20.5 mm at 90° in place of 18.5 to 24.5); −41.84 before elbow round E2 (ECRB no longer straightens the elbow at 90°); −38.30 before own-mesh stage 4b (re-pinned in quotes lane Q2); −40.00 before passive round M1 (Q1); re-pinned in the book pass 2026-11-28 (−39.60 before); re-measured in the cleanup pass of 2026-11-19; −34.27 at 50.8 N/cm²; −34.26 before tissue round 14; −32.39 before round P17's 85 mm medial head of triceps
    )?;

    // The same numbers worked out from the model file: the path's moment
    // arm, the force of the muscle model with the tendon at slack length,
    // and their product.
    let arm = Arm::atlas(Tendon::Rigid)?;
    let q = pose(&arm, &[("elbow_flexion", 90.0)])?;
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let (mut positive, mut negative, mut crossing) = (0.0, 0.0, 0);
    for muscle in arm.model.muscles() {
        let path = muscle.path.state(arm.model.skeleton(), &q)?;
        let lever = path.moment_arms[elbow];
        if lever.abs() < 1e-9 {
            continue;
        }
        crossing += 1;
        let force = muscle
            .parameters
            .rigid_tendon(path.length, 0.0, 1.0)?
            .tendon_force;
        let name = muscle.name.replace('_', " ");
        assert!((readout(&frame, &format!("{name}: moment arm"))? - 1e3 * lever).abs() < 1e-9);
        assert!((readout(&frame, &format!("{name}: force"))? - force).abs() < 1e-9);
        assert!((readout(&frame, &format!("{name}: torque"))? - force * lever).abs() < 1e-9);
        if lever > 0.0 {
            positive += force * lever;
        } else {
            negative += force * lever;
        }
    }
    assert_eq!(crossing, 18);
    assert!(
        (readout(&frame, "Positive side: torque of all, fully active")? - positive).abs() < 1e-9
    );
    assert!(
        (readout(&frame, "Negative side: torque of all, fully active")? - negative).abs() < 1e-9
    );
    Ok(())
}

#[test]
fn joint_levers_compares_elbow_peaks_with_murray_2002() -> TestResult {
    // The plot's points are the model's largest elbow moment arm between
    // 20° and 120° against the measured mean and the smallest and largest
    // measured peak of the same muscle (Murray et al. 2002, Table 3).
    let frame = lab("joint-levers", &[])?.frame();
    let peaks = plot(&frame, "elbow-peaks")?;
    let means = &peaks.series[1].points;
    let ranges = &peaks.series[2].points;
    let arm = Arm::atlas(Tendon::Rigid)?;
    let table = measurements("a_murray2002_table3_peak_moment_arms.csv")?;
    let measured = [
        ("biceps_long", "biceps brachii"),
        ("biceps_short", "biceps brachii"),
        ("brachialis", "brachialis"),
        ("brachioradialis", "brachioradialis"),
        ("pronator_teres", "pronator teres"),
        (
            "extensor_carpi_radialis_longus",
            "extensor carpi radialis longus",
        ),
        ("triceps_long", "triceps brachii"),
        ("triceps_lateral", "triceps brachii"),
        ("triceps_medial", "triceps brachii"),
    ];
    assert_eq!(means.len(), measured.len());
    let mut inside = 0;
    for (index, (model, source)) in measured.iter().enumerate() {
        let (peak, _) = peak_elbow_moment_arm(&arm, model)?;
        let found = row(&table, "muscle", source)?;
        let mean = 1e3 * number(found, "peak_moment_arm_mean_m")?;
        let (a, b) = (
            1e3 * number(found, "peak_moment_arm_range_from_m")?,
            1e3 * number(found, "peak_moment_arm_range_to_m")?,
        );
        assert!((means[index][0] - mean).abs() < 1e-9, "{model}");
        assert!((means[index][1] - 1e3 * peak).abs() < 1e-9, "{model}");
        assert!(
            (ranges[2 * index][0] - a).abs() < 1e-9 && (ranges[2 * index + 1][0] - b).abs() < 1e-9
        );
        if (a.min(b)..=a.max(b)).contains(&(1e3 * peak)) {
            inside += 1;
        }
    }
    // Step 2: brachioradialis is 76.9 mm against a mean of 77 mm (52.03 mm
    // before carpus round 3; re-pinned in the book pass 2026-11-28).
    quoted(&frame, "brachioradialis: largest, 20° to 120°", "76.86")?;
    quoted(&frame, "brachioradialis: measured largest, mean", "77.00")?;
    assert!(means.iter().all(|point| point[0] <= 77.0));
    // The bar of each listed path is labelled with its moment arm and torque.
    // Re-pinned in Q1 (2026-11-29) after passive round M1 ("45.6 mm,
    // 14.76 N·m" before); in the book pass 2026-11-28 ("45.5 mm, 14.70 N·m"
    // before); re-measured in the cleanup pass of 2026-11-19 (12.72 N·m at
    // 50.8 N/cm²; 17.14 N·m before tissue round 14).
    // Re-pinned in quotes lane Q2 (2026-11-30) after own-mesh stage 4b put
    // the biceps's insertion on its measured footprint ("45.6 mm, 16.07
    // N·m" before).
    // "46.7 mm, 16.58 N·m" before own-mesh stage 11 (`arm_origins`).
    assert!(labels(&frame).contains(&"46.7 mm, 16.56 N·m"));
    // Nine of the nine were inside the measured range from carpus round 3
    // (origins of brachioradialis and pronator teres at murray2002's Ds;
    // re-pinned in the book pass 2026-11-28; seven before) to own-mesh stage
    // 4b. A comparison with measurement, so not re-pinned: since stage 4b
    // ECRL's origin is the midpoint of `bernholt2020`'s footprint and its
    // peak, 25.6 mm, lies 0.4 mm below Murray's smallest, 26 mm (elbow round
    // E1, section 4). Checked last, so that the model's own quotes above are
    // still read (quotes lane Q2, 2026-11-30).
    assert_eq!(inside, 9, "inside Murray's range");
    Ok(())
}

#[test]
fn joint_levers_steps_read_as_the_chapter_says() -> TestResult {
    // Step 3: with the elbow at 90° extensor carpi ulnaris and extensor
    // digitorum straighten it, as Gray (p. 456) has them extend it;
    // extensor carpi radialis brevis, to which Gray gives no elbow action,
    // bends it a little, as all three of `ettema1998`'s arms did. Extensor
    // digiti minimi straightens it at 90° and 20°. The muscles from the
    // medial epicondyle bend it at 90°. Until own-mesh stage 4b the three
    // bent the elbow at 90° and straightened it at 20° (−3.243, −12.36 and
    // −9.701 mm); from it to elbow round E2 their origins were the
    // midpoints of `bernholt2020`'s footprints, and all three straightened
    // the elbow at 90° (ECRB −5.334 mm), ECRB bending it at 20° (2.757 mm).
    // Since E2 (2026-11-30) ECRB's line arises at the footprint's proximal
    // point (the model's own levers, re-pinned). These signs are the
    // model's own, read as the chapter quotes them: elbow round E3 found
    // that `ettema1998`'s three arms bent the elbow with extensor carpi
    // ulnaris, against Gray and the model (`atlas_forearm`'s
    // `the_ecu_line_turns_the_elbow_as_ettemas_three_arms_do`, which
    // fails), and the chapter says so.
    let bent = lab("joint-levers", &[])?.frame();
    for path in ["extensor carpi ulnaris", "extensor digitorum"] {
        assert!(
            readout(&bent, &format!("{path}: moment arm"))? < 0.0,
            "{path}"
        );
    }
    println!(
        "90°: ECRB {} mm",
        shown(readout(
            &bent,
            "extensor carpi radialis brevis: moment arm"
        )?)
    );
    quoted(&bent, "extensor carpi radialis brevis: moment arm", "4.920")?;
    for path in [
        "pronator teres",
        "flexor carpi radialis",
        "palmaris longus",
        "flexor carpi ulnaris",
        "flexor digitorum superficialis",
    ] {
        assert!(
            readout(&bent, &format!("{path}: moment arm"))? > 0.0,
            "{path}"
        );
    }
    assert!(readout(&bent, "extensor digiti minimi: moment arm")? < 0.0);
    // Re-pinned in the book pass 2026-11-28 (−3.159, −12.48 and −9.630 mm
    // before); re-measured in the cleanup pass of 2026-11-19 (−3.171, −12.48
    // and −9.632 mm before carpus round 2 seated the hand). ECRB 2.757 mm
    // before elbow round E2.
    let straight = lab("joint-levers", &[("elbow_flexion", 20.0)])?.frame();
    println!(
        "20°: ECRB {} mm",
        shown(readout(
            &straight,
            "extensor carpi radialis brevis: moment arm"
        )?)
    );
    quoted(
        &straight,
        "extensor carpi radialis brevis: moment arm",
        "2.323",
    )?;
    // Re-pinned by integration lane I1 (2026-11-28) after carpus round 4 (ECU held in its groove on the ulnar head, e4ee4249): −12.47 before.
    quoted(&straight, "extensor carpi ulnaris: moment arm", "−4.373")?;
    quoted(&straight, "extensor digitorum: moment arm", "−2.868")?;
    assert!(readout(&straight, "extensor digiti minimi: moment arm")? < 0.0);

    // Step 4: raising the arm sideways from the side.
    let sideways = lab("joint-levers", &[("joint", joint("shoulder_abduction")?)])?.frame();
    // Own-mesh stage 9 (2026-12-02; model-own values, re-pinned): the
    // shoulder's measured sites (`[shoulder_sites]` stages `shaft`, `head`
    // and `origins`, from the Delft deposit and the head frame) are the
    // default. Before them: deltoid acromial 24.13, supraspinatus 19.54,
    // subscapularis 3.109, −2.978 and −8.580, latissimus dorsi superior
    // 7.724, deltoid clavicular −30.44 and deltoid spinal −15.26 mm.
    // Issue I55 (2026-12-23; model-own values, re-pinned): the shoulder blade
    // rests where it was measured and moves. Before it, in the order below:
    // 25.51, 20.68, −1.400, −2.187, −10.80, −17.12, −30.49 and −13.78 mm.
    quoted(&sideways, "deltoid acromial: moment arm", "25.52")?;
    quoted(&sideways, "supraspinatus: moment arm", "19.27")?;
    // Subscapularis in its three parts since shoulder round 3 (one path,
    // 7.340 mm, before); re-measured in the cleanup pass of 2026-11-19.
    // Re-pinned in the book pass 2026-11-28, on the measured footprint
    // (shoulder round 4) and the head-and-neck wrap (shoulder rounds 6 and
    // 7): 10.65, 7.719 and 2.339 mm before. Since own-mesh stage 9 all
    // three parts bring the arm down, on the deposit's own part sites
    // (own-mesh stage 8 section 2).
    quoted(&sideways, "subscapularis superior: moment arm", "−1.332")?;
    quoted(&sideways, "subscapularis middle: moment arm", "−2.864")?;
    quoted(&sideways, "subscapularis inferior: moment arm", "−10.93")?;
    // Re-pinned in defaults round D1 (2026-12-01; model-own, no measurement
    // behind it): 6.394 mm before `[shaft_rims]` was turned on. In this pose
    // the old path was left straight through the humerus beyond its shaft
    // wrap's upper end; it now passes over the end's rim (own-mesh stage 6).
    // Own-mesh stage 9: on the deposit's twisted insertion it brings the arm
    // down, as the textbook says (7.724 mm before).
    // Issue I23 (2026-12-25; model-own, re-pinned): −17.67 mm before the
    // muscle's lines lay on the chest.
    quoted(&sideways, "latissimus dorsi superior: moment arm", "−22.84")?;
    quoted(&sideways, "deltoid clavicular: moment arm", "−25.95")?; // −30.44 before own-mesh stage 9; re-measured in the cleanup pass of 2026-11-19 (−30.52 before carpus round 2); −10.94 before shoulder round 2 freed the front deltoid from the humeral neck
    quoted(&sideways, "deltoid spinal: moment arm", "−8.804")?;
    // The two that raise it hardest are listed first.
    let order: Vec<&str> = sideways
        .readouts
        .iter()
        .filter_map(|found| found.label.strip_suffix(": moment arm"))
        .collect();
    assert_eq!(&order[..2], ["deltoid acromial", "supraspinatus"]);
    // The muscles the textbook lists as bringing the arm down (Gray 1918,
    // p. 319). Until own-mesh stage 9 subscapularis's upper part and the two
    // outer latissimus bundles were the exceptions (latissimus inferior
    // raised the arm, on the atlas's untwisted insertion); on the measured
    // sites every one of them brings it down (model-own signs).
    for path in [
        "pectoralis major clavicular",
        "pectoralis major sternocostal",
        "pectoralis major abdominal",
        "latissimus dorsi superior",
        "latissimus dorsi middle",
        "latissimus dorsi inferior",
        "teres major",
        "subscapularis superior",
        "subscapularis middle",
        "subscapularis inferior",
    ] {
        assert!(
            readout(&sideways, &format!("{path}: moment arm"))? < 0.0,
            "{path}"
        );
    }

    // The shoulder blade's own muscles have no leverage on the arm at the
    // side, where the blade rests; with the arm raised the blade follows it,
    // and they are listed.
    let listed = |frame: &Frame| {
        frame
            .readouts
            .iter()
            .any(|found| found.label == "trapezius ascending: moment arm")
    };
    assert!(!listed(&sideways));
    let raised = lab(
        "joint-levers",
        &[
            ("joint", joint("shoulder_abduction")?),
            ("shoulder_abduction", 60.0),
        ],
    )?
    .frame();
    assert!(listed(&raised));

    // Raising the arm forward and drawing it back, from the side.
    let forward = lab("joint-levers", &[("joint", joint("shoulder_flexion")?)])?.frame();
    for path in [
        "pectoralis major clavicular",
        "pectoralis major sternocostal",
        "pectoralis major abdominal",
        "deltoid clavicular",
        "coracobrachialis",
        "biceps long",
        "biceps short",
    ] {
        assert!(
            readout(&forward, &format!("{path}: moment arm"))? > 0.0,
            "{path}"
        );
    }
    // Own-mesh stage 9 (model-own signs): on the deposit's twisted
    // insertion latissimus dorsi inferior draws the arm back too, as the
    // textbook says; on the atlas's untwisted insertion it raised it.
    for path in [
        "latissimus dorsi superior",
        "latissimus dorsi middle",
        "latissimus dorsi inferior",
        "teres major",
        "deltoid spinal",
        "triceps long",
    ] {
        assert!(
            readout(&forward, &format!("{path}: moment arm"))? < 0.0,
            "{path}"
        );
    }

    // Step 5: turning the arm inward and outward.
    let turning = lab("joint-levers", &[("joint", joint("shoulder_rotation")?)])?.frame();
    for path in [
        "subscapularis superior",
        "subscapularis middle",
        "subscapularis inferior",
        "deltoid clavicular",
        "pectoralis major clavicular",
        "pectoralis major sternocostal",
        "pectoralis major abdominal",
        "latissimus dorsi superior",
        "latissimus dorsi middle",
        "latissimus dorsi inferior",
        "teres major",
    ] {
        assert!(
            readout(&turning, &format!("{path}: moment arm"))? > 0.0,
            "{path}"
        );
    }
    // Own-mesh stage 9 (model-own signs and values, re-pinned, 2026-12-02):
    // on the deposit's twisted insertion latissimus dorsi inferior turns the
    // arm inward with the rest of the muscle (outward before); deltoid
    // spinal on its measured insertion has −41.11 mm (−42.79 before), and
    // subscapularis superior on its measured origin 22.03 mm, so deltoid
    // spinal's leverage is now 1.87 times the next (twice or more before).
    for path in [
        "infraspinatus superior",
        "infraspinatus inferior",
        "teres minor",
    ] {
        assert!(
            readout(&turning, &format!("{path}: moment arm"))? < 0.0,
            "{path}"
        );
    }
    // Issue I55 (model-own): −41.11 mm and 1.87 times before the blade moved.
    quoted(&turning, "deltoid spinal: moment arm", "−34.54")?;
    let largest_other = turning
        .readouts
        .iter()
        .filter(|found| {
            found.label.ends_with(": moment arm") && found.label != "deltoid spinal: moment arm"
        })
        .map(|found| found.value.abs())
        .fold(0.0, f64::max);
    assert_eq!(format!("{:.2}", 34.54 / largest_other), "1.52");

    // Step 6: biceps turns the palm up, harder than any other path.
    let palm = lab("joint-levers", &[("joint", joint("forearm_pronation")?)])?.frame();
    // −10.38 and −10.20 before own-mesh stage 4b put the insertion on its
    // measured footprint (re-pinned in quotes lane Q2, 2026-11-30).
    quoted(&palm, "biceps long: moment arm", "−8.736")?; // −10.41 before; re-pinned in the book pass 2026-11-28
    quoted(&palm, "biceps short: moment arm", "−8.482")?; // −8.511 before issue I55; −8.534 before own-mesh stage 11 (`arm_origins`)
    let last: Vec<&str> = palm
        .readouts
        .iter()
        .filter_map(|found| found.label.strip_suffix(": moment arm"))
        .collect();
    assert_eq!(&last[last.len() - 2..], ["biceps short", "biceps long"]);

    // Step 7: extensor carpi ulnaris about wrist flexion, thumb up and palm up.
    let wrist = joint("wrist_flexion")?;
    let thumb_up = lab("joint-levers", &[("joint", wrist)])?.frame();
    // Re-pinned in the book pass 2026-11-28 (2.390 and −5.253 mm before):
    // since carpus round 3 the tendon is held over the triquetrum by the
    // extensor retinaculum and bends the wrist back in both postures.
    // Re-measured in the cleanup pass of 2026-11-19 (3.145 and −4.684 mm
    // before carpus round 2 hung the hand from the row).
    // Re-pinned by integration lane I1 (2026-11-28) after carpus round 4 (ECU held in its groove on the ulnar head, e4ee4249): −4.555 and −6.849 before.
    quoted(&thumb_up, "extensor carpi ulnaris: moment arm", "−5.783")?;
    let palm_up = lab(
        "joint-levers",
        &[("joint", wrist), ("forearm_pronation", -75.0)],
    )?
    .frame();
    quoted(&palm_up, "extensor carpi ulnaris: moment arm", "−6.483")?;
    Ok(())
}

/// The left, top, right and bottom edges, in pixels, of a bar of a chart
/// as a viewer `width` by `height` pixels looking with `camera` draws it.
fn bar_edges(item: &Item, camera: &Camera, size: [f64; 2]) -> Option<[f64; 4]> {
    let Item::Box {
        center,
        half_extents,
        ..
    } = item
    else {
        return None;
    };
    let corner = |sign: f64| {
        in_pixels(
            camera,
            size,
            &Vector3::new(
                center[0] + sign * half_extents[0],
                center[1] + sign * half_extents[1],
                center[2],
            ),
        )
    };
    bounding_box(&[corner(-1.0)?, corner(1.0)?])
}

/// Checks that the rows of a narrow `joint-levers` chart account for every
/// path that crosses the joint: each row's text is a path's name and its
/// moment arm to a tenth of a millimetre, and the paths without a row are
/// counted in a last line "and … more with less than … mm" that is true of
/// each of them; none of them has a larger moment arm than a path with a
/// row.
fn check_rows(frame: &Frame, bars: usize, state: &str) -> TestResult {
    let crossing = readout(frame, "Paths crossing the joint")?;
    let arms: Vec<(&str, f64)> = frame
        .readouts
        .iter()
        .filter_map(|found| {
            let name = found.label.strip_suffix(": moment arm")?;
            Some((name, found.value))
        })
        .collect();
    let mut rows: Vec<(&str, f64)> = Vec::new();
    let (mut more, mut under) = (0, f64::INFINITY);
    for text in labels(frame) {
        if let Some(rest) = text.strip_prefix("and ") {
            let (count, bound) = rest
                .strip_suffix(" mm")
                .and_then(|rest| rest.split_once(" more with less than "))
                .ok_or_else(|| format!("{state}: `{text}`"))?;
            more = count.parse()?;
            under = bound.parse()?;
        } else if let Some((name, value)) = text.rsplit_once(' ') {
            if let (Some((_, arm)), Ok(value)) = (
                arms.iter().find(|(found, _)| *found == name),
                value.parse::<f64>(),
            ) {
                assert!((value - arm).abs() <= 0.05 + 1e-9, "{state}: `{text}`");
                rows.push((name, *arm));
            }
        }
    }
    assert_eq!(rows.len(), bars, "{state}: a bar for each row");
    assert_eq!(
        (rows.len() + more) as f64,
        crossing,
        "{state}: rows and paths counted"
    );
    let smallest_row = rows
        .iter()
        .map(|(_, arm)| arm.abs())
        .fold(f64::INFINITY, f64::min);
    for (name, arm) in &arms {
        if rows.iter().any(|(found, _)| found == name) {
            continue;
        }
        assert!(
            arm.abs() < under && arm.abs() <= smallest_row,
            "{state}: {name}, {arm:.2} mm, is counted in the last line"
        );
    }
    Ok(())
}

#[test]
fn joint_levers_lays_its_chart_out_for_a_phone() -> TestResult {
    // In a view narrower than 400 pixels, as on a phone, the chart has each
    // path's name and moment arm on a line of text above its bar, in a view
    // twice as tall as it is wide. For every joint, at both ends of its
    // range, in its middle and where it starts, at the poses of the
    // chapter's steps, and in views from the narrowest a phone gives to the
    // widest: every label is inside the view and apart from the others, no
    // label lies over a bar and every bar is inside the view. Every path
    // that crosses the joint has a row or is counted in the last line.
    let mut lab = create("joint-levers")?;
    let controls = lab.describe().controls;
    let joints: Vec<(String, f64, f64, f64)> = controls
        .iter()
        .filter_map(|found| match found.kind {
            ControlKind::Range { min, max, .. } => {
                Some((found.name.clone(), min, max, found.default))
            }
            ControlKind::Choice { .. } => None,
        })
        .collect();
    let mut states: Vec<Vec<(String, f64)>> = Vec::new();
    for (index, (name, low, high, start)) in joints.iter().enumerate() {
        for angle in [*low, (0.5 * (low + high)).round(), *high, *start] {
            states.push(vec![("joint".into(), index as f64), (name.clone(), angle)]);
        }
    }
    let elbow = joint("elbow_flexion")?;
    for settings in [
        vec![("joint", elbow), ("elbow_flexion", 20.0)],
        vec![("joint", elbow), ("forearm_pronation", -75.0)],
        vec![
            ("joint", joint("wrist_flexion")?),
            ("forearm_pronation", -75.0),
        ],
    ] {
        states.push(
            settings
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
        );
    }
    for width in PHONE_VIEW_WIDTHS {
        lab.set_view_width(width);
        let camera = view_of(lab.as_ref());
        let size = phone_view(&camera, width);
        assert_eq!(size[1], 2.0 * width, "a view twice as tall as it is wide");
        for settings in &states {
            for (name, _, _, start) in &joints {
                lab.set(name, *start)?;
            }
            for (name, value) in settings {
                lab.set(name, *value)?;
            }
            let state = format!("{width} px wide, {settings:?}");
            let frame = lab.frame();
            check_view_in(lab.as_ref(), &[], &state, &[size])?;
            let shown = label_items(&frame, &camera, size, TYPICAL_LETTER_WIDTH);
            check_labels_fit(&shown, size, &state)?;
            let bars: Vec<[f64; 4]> = frame
                .scene
                .iter()
                .filter_map(|item| bar_edges(item, &camera, size))
                .collect();
            for bar in &bars {
                assert!(
                    bar[0] >= 2.0 && bar[2] <= size[0] - 2.0 && bar[3] <= size[1] - 2.0,
                    "{state}: a bar reaches outside the view"
                );
                for label in &shown {
                    assert!(
                        !overlap(*bar, label.edges),
                        "{state}: `{}` lies over a bar",
                        label.text
                    );
                }
            }
            check_rows(&frame, bars.len(), &state)?;
        }
    }
    // In a view as wide as the book's the chart is the wide one again.
    lab.set_view_width(460.0);
    for (name, _, _, start) in &joints {
        lab.set(name, *start)?;
    }
    lab.set("joint", elbow)?;
    // Re-pinned in Q1 (2026-11-29) after passive round M1: "45.6 mm,
    // 14.76 N·m" before. Re-pinned in the book pass 2026-11-28 (the biceps's
    // measured share, joint rounds 13-16): "45.5 mm, 14.70 N·m" in the
    // cleanup pass of 2026-11-19. Re-pinned in quotes lane Q2 (2026-11-30)
    // after own-mesh stage 4b's measured biceps insertion: "45.6 mm, 16.07
    // N·m" before.
    // "46.7 mm, 16.58 N·m" before own-mesh stage 11 (`arm_origins`).
    assert!(labels(&lab.frame()).contains(&"46.7 mm, 16.56 N·m"));
    Ok(())
}

// ---------------------------------------------------------------------------
// Fitting the arm to a person

/// The motions of the `fit-to-person` lab, as its readouts name them, in
/// the order of the chapter's table, with the coordinate each turns, the
/// way it turns it and the posture of Holzbaur et al. (2007).
type Motion = (
    &'static str,
    &'static str,
    bool,
    &'static [(&'static str, f64)],
);

const MOTIONS: [Motion; 6] = [
    (
        "Shoulder: raising sideways",
        "shoulder_abduction",
        true,
        &[("shoulder_abduction", 60.0)],
    ),
    (
        "Shoulder: pulling down",
        "shoulder_abduction",
        false,
        &[("shoulder_abduction", 60.0)],
    ),
    (
        "Elbow: bending",
        "elbow_flexion",
        true,
        &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
    ),
    (
        "Elbow: straightening",
        "elbow_flexion",
        false,
        &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
    ),
    (
        "Wrist: bending toward the palm",
        "wrist_flexion",
        true,
        &[("elbow_flexion", 90.0), ("forearm_pronation", 70.0)],
    ),
    (
        "Wrist: bending back",
        "wrist_flexion",
        false,
        &[("elbow_flexion", 90.0), ("forearm_pronation", 70.0)],
    ),
];

/// The columns of Table 1 of Holzbaur et al. (2007) for the same motions.
const MEASURED_COLUMNS: [&str; 6] = [
    "shoulder_abduction_moment_Nm",
    "shoulder_adduction_moment_Nm",
    "elbow_flexion_moment_Nm",
    "elbow_extension_moment_Nm",
    "wrist_flexion_moment_Nm",
    "wrist_extension_moment_Nm",
];

const PEOPLE: [&str; 10] = ["M1", "M2", "M3", "M4", "M5", "F1", "F2", "F3", "F4", "F5"];

fn person(index: usize, rule: f64) -> Result<Frame, Failure> {
    Ok(lab("fit-to-person", &[("person", index as f64), ("rule", rule)])?.frame())
}

fn ratio(frame: &Frame, motion: &str) -> Result<f64, Failure> {
    readout(frame, &format!("{motion}: model ÷ measured"))
}

#[test]
fn fit_to_person_reproduces_the_worked_example() -> TestResult {
    let frame = person(0, 0.0)?;
    assert!(frame.notice.is_empty(), "{}", frame.notice);
    quoted(&frame, "Every length ×", "1.004")?;
    quoted(&frame, "Every muscle volume ×", "1.117")?;
    // Optimal fibre lengths are not scaled (owner's ruling of 2026-11-17;
    // before it 1.004 and 1.112, 62.46, 0.799, 33.13 and 0.532).
    quoted(&frame, "Every optimal fibre length ×", "1.000")?;
    quoted(&frame, "Every maximum isometric force ×", "1.117")?;
    // The values below were re-measured in the cleanup pass of 2026-11-19 (58.7 N/cm² since the muscle
    // refit round; before it 56.67, 63.42, 0.811, 31.65, 35.48 and 0.569).
    // Re-pinned in the book pass 2026-11-28 (brachioradialis and pronator
    // teres at murray2002's Ds since carpus round 3, the shoulder's part
    // shares and two-joint rule since shoulder round 6): before, 62.29,
    // 69.70, 0.891, 35.12, 39.37, 0.632.
    // Re-pinned again in the book pass 2026-11-28 after R26a's forearm fibre lengths (ECRL's force fell): 69.07, 77.31,
    // 0.989 and 77.46 by hand before; straightening unchanged.
    // R26b: 68.69, 76.89, 0.983 and 77.03 by hand before (re-pinned after R26b's pronator teres fibres (book pass 2026-11-28)).
    // Re-pinned by integration lane I1 (2026-11-28) after carpus round 4 (ECU held in its groove on the ulnar head, e4ee4249): 68.19, 76.32, 0.976, 35.56,
    // and by hand 76.47 and 39.88 before.
    // Re-pinned in Q1 (2026-11-29) after passive round M1 (measured operating
    // lengths of biceps, triceps and brachioradialis; the softer passive
    // curve): 68.24, 76.38, 0.977, 35.55, 39.86, 0.640 and by hand 76.53 and
    // 39.87 before.
    // Re-pinned in quotes lane Q2 (2026-11-30) after own-mesh stage 4b's
    // measured elbow attachments (the model's own values): 71.72, 80.31,
    // 1.027, 36.55, 40.99, 0.658 and by hand 80.43 and 40.99 before.
    // ECRB, ECU and ED, which bent the elbow at 90° before, now straighten
    // it from `bernholt2020`'s origins, and triceps long and lateral have
    // larger levers (elbow round E1): bending falls, straightening rises.
    quoted(&frame, "Elbow: bending: model at its own size", "69.37")?; // 69.32 before issue I55 (the shoulder blade moving); 67.00 before issue I54 (the biceps's long head over the humeral head, both tendons set with the shoulder blade turning; model-own); 69.80 before own-mesh stage 11 (the biceps's measured scapular origins, `arm_origins`; model-own);  69.76 before elbow round E4 (the triceps on the olecranon); 68.87 before elbow round E2; 71.72 before stage 4b; 71.61 before carpus round 7; since round 4 at the voluntary ceiling, 0.96; 64.67 fully active; 55.82 before tissue round 14; 55.92 before P17
    quoted(&frame, "Elbow: bending: model", "77.69")?; // 77.64 before issue I55; 74.99 before issue I54; 78.17 before own-mesh stage 11; 78.13 before elbow round E4; 77.14 before elbow round E2; 80.31 before stage 4b; 80.19 before carpus round 7; 72.37 fully active; 62.43 before tissue round 14
    quoted(&frame, "Elbow: bending: measured", "78.20")?;
    quoted(&frame, "Elbow: bending: model ÷ measured", "0.994")?; // 0.993 before issue I55; 0.959 before issue I54; 1.000 before own-mesh stage 11; 0.999 before elbow round E4; 0.986 before elbow round E2; 1.027 before stage 4b; 1.025 before carpus round 7; 0.925 fully active; 0.798 before tissue round 14
    quoted(
        &frame,
        "Elbow: straightening: model at its own size",
        "35.24", // 35.19 before issue I55; 35.21 before issue I54; 35.10 before own-mesh stage 11; 40.11 before elbow round E4 (the triceps on the olecranon, its lever falling with flexion); 40.87 before elbow round E2; 36.55 before stage 4b; 36.61 fully active; 31.55 before tissue round 14; 29.67 before P17
    )?;
    quoted(&frame, "Elbow: straightening: model", "39.51")?; // 39.45 before issue I55; 39.47 before issue I54; 39.36 before own-mesh stage 11; 44.98 before elbow round E4; 45.83 before elbow round E2; 40.99 before stage 4b; 41.04 fully active; 35.37 before tissue round 14
    quoted(&frame, "Elbow: straightening: model ÷ measured", "0.634")?; // 0.633 before issue I55; 0.634 before issue I54; 0.632 before own-mesh stage 11; 0.722 before elbow round E4; 0.736 before elbow round E2; 0.658 before stage 4b; 0.659 fully active; 0.568 before tissue round 14
                                                                        // The chapter's estimate by hand, the model's torque at its own size
                                                                        // times body mass times stature: 62.60 and 35.38 N·m.
    for (name, own, estimate) in [
        ("Elbow: bending", 69.37, "77.80"), // 69.32 and 77.74 before issue I55; 67.00 and 75.14 before issue I54; 69.76 and 78.23 before own-mesh stage 11; 68.87 and 77.24 before elbow round E2; 71.72 and 80.43 before own-mesh stage 4b; 71.61 and 80.31 before carpus round 7; 68.24 and 76.53 before passive round M1 (Q1); 68.69 and 77.03 before R26b; 69.07 and 77.46 before R26a; 62.29 and 69.86 before the book pass 2026-11-28
        ("Elbow: straightening", 35.24, "39.52"), // 35.19 and 39.46 before issue I55; 35.21 and 39.49 before issue I54; 35.10 and 39.36 before own-mesh stage 11; 40.11 and 44.98 before elbow round E4; 40.87 and 45.83 before elbow round E2; 36.55 and 40.99 before own-mesh stage 4b; 35.55 and 39.87 before passive round M1 (Q1); 35.12 and 39.39 before
    ] {
        let by_hand = own * 1.117 * 1.004;
        assert_eq!(format!("{by_hand:.2}"), estimate, "{name}");
    }

    // Independently: the arm scaled to M1 and its strength worked out with
    // the arm model's own test helpers; and the derivation of the chapter,
    // that body mass enters only through the forces: every torque is the one
    // of the model made M1's stature at its own body mass, times the
    // body-mass ratio.
    let table = measurements("c_holzbaur2007mom_table1_max_isometric_moments.csv")?;
    let m1 = row(&table, "subject", "M1")?;
    let (stature, mass) = (number(m1, "height_m")?, number(m1, "body_mass_kg")?);
    let scaled = scaled_atlas(stature, mass)?;
    let own = Arm::atlas(Tendon::Rigid)?;
    let tall = scaled_atlas(stature, own.definition.subject.body_mass_kg)?;
    for (before, after) in own.model.muscles().iter().zip(scaled.model.muscles()) {
        assert_eq!(
            before.parameters.optimal_fiber_length, after.parameters.optimal_fiber_length,
            "{}",
            before.name
        );
    }
    // The atlas man, whom every ratio of the chapter is taken against.
    assert!((own.definition.subject.stature_m - 1.72).abs() < 1e-12);
    assert!((own.definition.subject.body_mass_kg - 65.0).abs() < 1e-12);
    let body_mass_ratio = mass / own.definition.subject.body_mass_kg;
    // The lab drives the muscles at the voluntary ceiling (round 4).
    for (name, coordinate, positive, posture) in MOTIONS {
        let pick = |(up, down): (f64, f64)| if positive { up } else { down };
        // At the shoulder the moment is the ball joint's (issue I58).
        let held = |arm: &Arm| -> Result<f64, Failure> {
            let q = pose(arm, posture)?;
            Ok(pick(if coordinate.starts_with("shoulder") {
                strength_at_the_ball_joint(arm, coordinate, &q, VOLUNTARY)?
            } else {
                strength_at(arm, coordinate, &q, VOLUNTARY)?
            }))
        };
        let (model, at_own_size, at_own_mass) = (held(&scaled)?, held(&own)?, held(&tall)?);
        assert!(
            (readout(&frame, &format!("{name}: model"))? - model).abs() < 1e-9,
            "{name}"
        );
        assert!(
            (readout(&frame, &format!("{name}: model at its own size"))? - at_own_size).abs()
                < 1e-9,
            "{name}"
        );
        assert!(
            (model - body_mass_ratio * at_own_mass).abs() < 1e-9 * model,
            "{name}: torque is not in proportion to body mass at one stature"
        );
    }
    Ok(())
}

#[test]
fn fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold() -> TestResult {
    let table = measurements("c_holzbaur2007mom_table1_max_isometric_moments.csv")?;
    let text = chapter("arm/scaling.md")?;
    let mut rows = std::collections::HashMap::new();
    for line in text.lines() {
        let cells: Vec<String> = line
            .split('|')
            .map(|cell| cell.trim().to_string())
            .collect();
        if let Some(name) = cells.get(1) {
            rows.insert(name.clone(), cells.clone());
        }
    }
    for (index, name) in PEOPLE.iter().enumerate() {
        let frame = person(index, 0.0)?;
        let measured = row(&table, "subject", name)?;
        let stature = number(measured, "height_m")?;
        let mass = number(measured, "body_mass_kg")?;
        assert!(
            (readout(&frame, "Stature")? - stature).abs() < 1e-12,
            "{name}"
        );
        assert!(
            (readout(&frame, "Body mass")? - mass).abs() < 1e-12,
            "{name}"
        );
        for ((motion, ..), column) in MOTIONS.iter().zip(MEASURED_COLUMNS) {
            let shown_value = readout(&frame, &format!("{motion}: measured"))?;
            assert!(
                (shown_value - number(measured, column)?).abs() < 1e-12,
                "{name} {motion}"
            );
        }
        // The row of the chapter's table for this person: stature and body
        // mass, then the ratio in each motion the table lists.
        let cells = rows
            .get(*name)
            .ok_or_else(|| format!("no row for {name}"))?;
        assert_eq!(cells[2], format!("{stature:.3} m, {mass:.1} kg"), "{name}");
        let motions: Vec<&str> = if name.starts_with('M') {
            MOTIONS.iter().map(|(motion, ..)| *motion).collect()
        } else {
            vec!["Elbow: bending", "Elbow: straightening"]
        };
        for (column, motion) in motions.iter().enumerate() {
            let value = ratio(&frame, motion)?;
            assert_eq!(cells[3 + column], format!("{value:.2}"), "{name} {motion}");
        }
    }
    // The mean over the five men.
    let frame = person(0, 0.0)?;
    let mean = rows.get("Mean").ok_or("no mean row")?;
    for (column, (motion, ..)) in MOTIONS.iter().enumerate() {
        let value = readout(
            &frame,
            &format!("{motion}: five men, mean of model ÷ measured"),
        )?;
        assert_eq!(mean[3 + column], format!("{value:.2}"), "{motion}");
    }
    Ok(())
}

#[test]
fn fit_to_person_steps_read_as_the_chapter_says() -> TestResult {
    let men: Vec<Frame> = (0..5)
        .map(|index| person(index, 0.0))
        .collect::<Result<_, _>>()?;
    let column = |motion: &str| -> Result<Vec<f64>, Failure> {
        men.iter().map(|frame| ratio(frame, motion)).collect()
    };
    // Step 2: in every man the model raises the arm sideways with 0.46 to
    // 0.74 of his strength (re-measured in the cleanup pass of 2026-11-19, with shoulder round 3's
    // measured shares and 58.7 N/cm²; 0.34 to 0.56 before them) (with shoulder round 2's freed deltoid and tissue
    // round 14's elbow muscles at their measured shares; 0.34 to 0.55
    // before both; 0.33 to 0.54 with fibre lengths scaled with stature) and
    // pulls it down harder than he did.
    let raising = column("Shoulder: raising sideways")?;
    let low = raising.iter().copied().fold(f64::INFINITY, f64::min);
    let high = raising.iter().copied().fold(0.0, f64::max);
    assert_eq!(
        (format!("{low:.2}"), format!("{high:.2}")),
        // Re-pinned in the book pass 2026-11-28 (0.44 to 0.71 before; the
        // deltoid's measured part shares and the two-joint rule of shoulder
        // round 6).
        // Re-pinned in Q1 (2026-11-29) after passive round M1 (0.54 to 0.87
        // before).
        // Re-pinned in own-mesh stage 9 (2026-12-02; model-own) when the
        // shoulder's measured sites became the default (0.55 to 0.90 before).
        // Re-pinned in own-mesh stage 11 (2026-12-02; model-own) when the
        // biceps's and the long triceps's measured scapular origins became
        // the default (0.60 to 0.97 before): both biceps heads now pull the
        // arm in further near the side (abduction levers −18.7 and −27.8 mm
        // at 0°, were −17.9 and −25.3).
        // Re-pinned for issue I54 (2026-12-23; model-own): led over the head
        // of the humerus the biceps's long head raises the arm sideways a
        // little (+13.1 mm at the side) where it drew it in (0.57 to 0.93
        // before).
        // Re-pinned for issues I55 and I58 (2026-12-23; model-own): the
        // shoulder blade moves, and the moment is the ball joint's, which a
        // dynamometer measures (0.61 to 1.00 before, the blade still).
        ("0.49".to_string(), "0.80".to_string()) // 0.46 to 0.74 fully active (round 4)
    );
    // ... and pulls it down with 1.13 to 1.30 times his (newly pinned in Q1;
    // the chapter printed 1.11 to 1.29 from before passive round M1; 1.10 to
    // 1.27 before own-mesh stage 9's measured shoulder sites). Re-pinned in
    // own-mesh stage 10 (2026-12-02; model-own) when pectoralis major's parts
    // became fans of lines from their measured trunk origins (1.17 to 1.35
    // before). Re-pinned in own-mesh stage 11 (2026-12-02; model-own) when
    // the biceps's and the long triceps's measured scapular origins became
    // the default (1.13 to 1.30 before): the long head of triceps pulls the
    // arm in with more leverage (−28.1 mm at 0°, was −21.2).
    let pulling = column("Shoulder: pulling down")?;
    let low = pulling.iter().copied().fold(f64::INFINITY, f64::min);
    let high = pulling.iter().copied().fold(0.0, f64::max);
    assert_eq!(
        (format!("{low:.2}"), format!("{high:.2}")),
        ("1.25".to_string(), "1.44".to_string()) // 1.22 to 1.40 before issue I55
    );
    // In three of six motions the model errs the same way for all five men
    // (four until passive round M1, when straightening was also one; Q1,
    // 2026-11-29). Earlier: in bending the wrist towards the palm only M5 was
    // on the other side, and in bending the elbow M2 and M5 (tissue round 14;
    // only M2, 1.06, from modelling round M-A).
    for (motion, ..) in MOTIONS {
        let above = column(motion)?
            .into_iter()
            .filter(|value| *value > 1.0)
            .count();
        // Re-counted in the cleanup pass of 2026-11-19 (58.7 N/cm²): bending
        // the wrist towards the palm, every man but M3 (M5 alone before);
        // bending the elbow, M2, M3 and M5 (M2 and M5 since tissue round 14,
        // M2 alone before); straightening it, M3 (none before).
        // Round 4, at the voluntary ceiling (0.96): pulling down, M1, M2
        // and M5 (all five fully active); bending the wrist towards the
        // palm, M4 and M5; bending the elbow, M2 and M5; straightening it,
        // none.
        // Re-counted in the book pass 2026-11-28: pulling down, all five
        // (three before); bending the wrist towards the palm, all but M3
        // (M4 and M5 before); bending the elbow, M2, M3 and M5 (M2 and M5).
        // Re-counted in Q1 (2026-11-29) after passive round M1: bending the
        // elbow, every man but M4 (M2, M3 and M5 before); straightening it,
        // M3 (none before).
        // Re-counted in quotes lane Q2 (2026-11-30) after own-mesh stage
        // 4b's measured elbow attachments: bending the elbow, M2, M3 and M5
        // (M1 too before, at 1.027; now 0.986).
        let expected = match motion {
            "Shoulder: pulling down" => 5,
            "Wrist: bending toward the palm" => 4,
            "Elbow: bending" => 3,
            // Elbow round E4: straightening, none (M3 before, 1.12; now
            // 0.98), the triceps on the olecranon.
            "Elbow: straightening" => 0,
            _ => 0,
        };
        assert_eq!(above, expected, "{motion}");
    }
    assert!(ratio(&men[4], "Wrist: bending toward the palm")? > 1.0);
    // The spread from man to man: a factor of 1.4, 1.7 and 1.9 (1.8 with
    // fibre lengths scaled with stature).
    for (motion, factor) in [
        ("Elbow: bending", "1.4"),
        ("Elbow: straightening", "1.7"),
        ("Wrist: bending toward the palm", "1.9"),
    ] {
        let values = column(motion)?;
        let spread = values.iter().copied().fold(0.0, f64::max)
            / values.iter().copied().fold(f64::INFINITY, f64::min);
        assert_eq!(format!("{spread:.1}"), factor, "{motion}");
    }
    // Step 3: M1 and M4 weigh the same; M4 is 5 cm taller, and the model
    // holds 1.4 per cent more for him (1.0 per cent before tissue round 14;
    // 62.46 N·m for both with fibre lengths
    // scaled with stature, when stature dropped out).
    // re-measured in the cleanup pass of 2026-11-19 (63.42 and 64.31 N·m at 50.8 N/cm²).
    // Re-pinned in the book pass 2026-11-28 (69.70 and 70.66 N·m, 1.014,
    // F5 2.33 before).
    // Re-pinned again in the book pass 2026-11-28 after R26a's forearm fibre lengths: 77.31 and 78.49 N·m, F5 2.59,
    // M2 1.318 and 1.081, means 1.118 and 0.989 before.
    // R26b (re-pinned after R26b's pronator teres fibres (book pass 2026-11-28)): 76.89 and 78.06 N·m, F5 2.58,
    // M2 1.311 and 1.075, means 1.112 and 0.983 before.
    // Re-pinned by integration lane I1 (2026-11-28) after carpus round 4 (ECU held in its groove on the ulnar head, e4ee4249): 76.32 and 77.50 N·m,
    // M2 1.302, means 1.104 and 0.976 before.
    // Re-pinned in Q1 (2026-11-29) after passive round M1: 76.38 and 77.56
    // N·m, 1.015, F5 2.56, M2 1.303 and 1.068, means 1.105 and 0.977 before.
    // Re-pinned in quotes lane Q2 (2026-11-30) after own-mesh stage 4b's
    // measured elbow attachments: 80.31 and 81.75 N·m, 1.018, F5 2.70, M2
    // 1.371 and 1.125, means 1.164 and 1.030 before.
    quoted(&men[0], "Elbow: bending: model", "77.69")?; // 77.64 before issue I55; 74.99 before issue I54; 78.17 before own-mesh stage 11; 78.13 before elbow round E4; 77.14 before elbow round E2; 80.19 before carpus round 7; // 72.37 fully active; 62.43 before tissue round 14
    quoted(&men[3], "Elbow: bending: model", "79.23")?; // 79.17 before issue I55; 76.14 before issue I54; 79.68 before own-mesh stage 11 (`arm_origins`); 79.64 before elbow round E4; 78.62 before elbow round E2; 81.75 before stage 4b; 81.74 before hand round H2r (FDS, which crosses the elbow, at its measured operating length; re-pinned); 81.62 before carpus round 7; // 73.35 fully active; 63.02 before tissue round 14
    quoted(&men[3], "Elbow: bending: measured", "82.10")?;
    let gain =
        readout(&men[3], "Elbow: bending: model")? / readout(&men[0], "Elbow: bending: model")?;
    assert_eq!(format!("{gain:.3}"), "1.020"); // 1.015 before issue I54; 1.019 before own-mesh stage 11; 1.018 before own-mesh stage 4b; 1.015 before passive round M1 (Q1); 1.014 before the book pass 2026-11-28; 1.010 before tissue round 14
                                               // By hand, body mass times stature would give 1.030.
    assert_eq!(format!("{:.3}", 1.778 / 1.727), "1.030");
    // Step 4: F5 is M4's size, so the model holds the same for her.
    let f5 = person(9, 0.0)?;
    quoted(&f5, "Elbow: bending: model", "79.23")?; // 79.17 before issue I55; 76.14 before issue I54; 79.68 before own-mesh stage 11; 79.64 before elbow round E4; 78.62 before elbow round E2; 81.75 before own-mesh stage 4b; 81.74 before hand round H2r (re-pinned); 81.62 before carpus round 7; 77.56 before passive round M1 (Q1); 77.50 before carpus round 4; 78.06 before R26b; 78.49 before R26a; 70.66 before the book pass 2026-11-28; 73.35 fully active; re-measured in the cleanup pass of 2026-11-19; 64.31 at 50.8 N/cm², 63.02 before tissue round 14
    quoted(&f5, "Elbow: bending: measured", "30.30")?;
    assert_eq!(format!("{:.2}", ratio(&f5, "Elbow: bending")?), "2.61"); // 2.51 before issue I54; 2.63 before own-mesh stage 11; 2.59 before elbow round E2; 2.70 before own-mesh stage 4b; 2.69 before carpus round 7; 2.56 before passive round M1 (Q1); 2.58 before R26b; 2.59 before R26a; 2.33 before the book pass 2026-11-28; 2.42 fully active; re-measured in the cleanup pass of 2026-11-19; 2.12 at 50.8 N/cm²; 2.08 before tissue round 14; 2.06 before
                                                                         // Every woman bends the elbow less hard than the model made her size.
    for index in 5..10 {
        assert!(ratio(&person(index, 0.0)?, "Elbow: bending")? > 1.0);
    }
    // Step 5: the model's points rise with body mass, but two people of one
    // body mass and different statures (M1 and M4) get different points, and
    // two of one size (M4 and F5) the same.
    for (name, motion) in [
        ("elbow-bending", "Elbow: bending: model"),
        ("elbow-straightening", "Elbow: straightening: model"),
    ] {
        let line = &plot(&men[0], name)?.series[0].points;
        assert_eq!(line.len(), 10);
        assert!(line.windows(2).all(|pair| pair[0][0] <= pair[1][0]));
        let (m1, m4) = (readout(&men[0], motion)?, readout(&men[3], motion)?);
        assert!(m4 > m1, "{name}");
        for value in [m1, m4] {
            assert!(
                line.iter()
                    .any(|point| (point[0] - 72.6).abs() < 1e-9 && (point[1] - value).abs() < 1e-9),
                "{name}"
            );
        }
        assert!((readout(&f5, motion)? - m4).abs() < 1e-9, "{name}");
    }
    // Step 6: muscle volume with stature cubed.
    // re-measured in the cleanup pass of 2026-11-19 (1.081, 0.887, 0.916 and 0.810 at 50.8 N/cm²).
    // Re-pinned in the book pass 2026-11-28 (1.188, 0.974, 1.006 and 0.890
    // before).
    quoted(&men[1], "Elbow: bending: model ÷ measured", "1.328")?; // 1.327 before issue I55; 1.279 before issue I54; 1.336 before own-mesh stage 11; 1.335 before elbow round E4; 1.318 before elbow round E2; 1.371 before own-mesh stage 4b; 1.369 before carpus round 7 (FCU's tendon re-set by the measured pisiform); 1.233 fully active; 1.062 before tissue round 14; 1.057 before the ruling, 1.064 before P17
    let cubed: Vec<Frame> = (0..5)
        .map(|index| person(index, 1.0))
        .collect::<Result<_, _>>()?;
    quoted(&cubed[1], "Elbow: bending: model ÷ measured", "1.089")?; // 1.088 before issue I55; 1.049 before issue I54; 1.096 before own-mesh stage 11; 1.095 before elbow round E4; 1.081 before elbow round E2; 1.125 before own-mesh stage 4b; 1.123 before carpus round 7; 1.011 fully active; 0.871 before tissue round 14; 0.867; 0.872
    quoted(
        &men[0],
        "Elbow: bending: five men, mean of model ÷ measured",
        "1.129", // 1.128 before issue I55; 1.084 before issue I54; 1.135 before own-mesh stage 11; 1.134 before elbow round E4; 1.119 before elbow round E2; 1.164 before own-mesh stage 4b; 1.162 before carpus round 7; 1.045 fully active; 0.897 before tissue round 14; 0.889; 0.899
    )?;
    quoted(
        &cubed[0],
        "Elbow: bending: five men, mean of model ÷ measured",
        "0.999", // 0.998 before issue I55; 0.959 before issue I54; 1.004 before own-mesh stage 11; 1.003 before elbow round E4; 0.991 before elbow round E2; 1.030 before own-mesh stage 4b; 1.028 before carpus round 7; 0.924 fully active; 0.793 before tissue round 14; 0.786; 0.795
    )?;
    // All five men are heavier for their height than the atlas man, so the
    // second rule gives every one of them less muscle.
    for (by_mass, by_stature) in men.iter().zip(&cubed) {
        assert!(
            readout(by_stature, "Every muscle volume ×")?
                < readout(by_mass, "Every muscle volume ×")?
        );
    }
    Ok(())
}

#[test]
fn scaling_keeps_brachioradialis_and_biceps_inside_the_measured_range_only_over_a_band_of_statures(
) -> TestResult {
    // Murray et al. (2002), Table 3: the largest moment arm of brachioradialis
    // was 70 to 90 mm, that of biceps 42 to 54 mm.
    //
    // Restated in the book pass 2026-11-28. Until carpus round 3 the atlas's
    // brachioradialis peaked at 52.0 mm, and no single stature put it and
    // biceps both inside their ranges (it would have needed 2.31 m, at which
    // biceps reached 61.8 and 62.0 mm). Since its origin was placed at
    // murray2002's Ds, both are inside at the atlas man's own size, and
    // scaling, which multiplies every moment arm by one factor, keeps both
    // inside only over a band of statures: their ratio is the atlas man's.
    let table = measurements("a_murray2002_table3_peak_moment_arms.csv")?;
    let range = |muscle: &str| -> Result<(f64, f64), Failure> {
        let found = row(&table, "muscle", muscle)?;
        Ok((
            1e3 * number(found, "peak_moment_arm_range_from_m")?,
            1e3 * number(found, "peak_moment_arm_range_to_m")?,
        ))
    };
    let radial = range("brachioradialis")?;
    let biceps = range("biceps brachii")?;
    assert!((radial.0 - 70.0).abs() < 1e-9 && (radial.1 - 90.0).abs() < 1e-9);
    assert!((biceps.0 - 42.0).abs() < 1e-9 && (biceps.1 - 54.0).abs() < 1e-9);
    let arm = Arm::atlas(Tendon::Rigid)?;
    let peak = |arm: &Arm, muscle: &str| -> Result<f64, Failure> {
        Ok(1e3 * peak_elbow_moment_arm(arm, muscle)?.0)
    };
    // The peaks and the band are the model's own values; whether each peak
    // lies in Murray's range is the measured check. Re-pinned in quotes lane
    // Q2 (2026-11-30) after own-mesh stage 4b put the biceps's insertion on
    // its measured footprint (R44a): the biceps's peaks were 46.1 and 46.3
    // mm and the band 1.57 to 2.01 m; biceps now sets the band's top.
    let muscles = [
        ("brachioradialis", radial, "76.9"),
        ("biceps_long", biceps, "48.3"),
        ("biceps_short", biceps, "48.5"), // 48.6 before issue I55
    ];
    let (mut low, mut high) = (0.0_f64, f64::INFINITY);
    for (muscle, (from, to), expected) in muscles {
        let at_atlas_size = peak(&arm, muscle)?;
        assert_eq!(format!("{at_atlas_size:.1}"), expected, "{muscle}");
        assert!((from..=to).contains(&at_atlas_size), "{muscle}");
        low = low.max(from / at_atlas_size);
        high = high.min(to / at_atlas_size);
    }
    let stature = arm.definition.subject.stature_m;
    assert_eq!(
        (
            format!("{:.2}", stature * low),
            format!("{:.2}", stature * high)
        ),
        ("1.57".to_string(), "1.91".to_string())
    );
    // Scaled to either end of that band, every moment arm grows by the same
    // factor, so the three peaks keep the atlas man's ratio.
    for factor in [low, high] {
        let scaled = scaled_atlas(stature * factor, arm.definition.subject.body_mass_kg)?;
        for (muscle, (from, to), _) in muscles {
            let found = peak(&scaled, muscle)?;
            assert!(
                (found - factor * peak(&arm, muscle)?).abs() < 1e-6,
                "{muscle}"
            );
            assert!(found >= from - 1e-6 && found <= to + 1e-6, "{muscle}");
        }
    }
    Ok(())
}

#[test]
fn the_tendons_and_forces_the_anatomy_chapter_singles_out() -> TestResult {
    let arm = Arm::atlas(Tendon::Rigid)?;
    let parameters = |name: &str| -> Result<_, Failure> {
        let index = arm
            .muscle(name)
            .ok_or_else(|| format!("no muscle {name}"))?;
        Ok(arm.model.muscles()[index].parameters)
    };
    // Fibres as long as the whole path: a tendon of 1 mm. Before modelling
    // round M-A teres major and the lowest bundle of latissimus dorsi had
    // one too; teres major's fibres are now no longer than the muscle
    // measured by MRI, and the bundle's path is lengthened for its measured
    // tendon (the chapter is to follow).
    for name in ["pronator_quadratus", "supinator"] {
        assert!(
            (parameters(name)?.tendon_slack_length - 0.001).abs() < 1e-9,
            "{name}"
        );
    }
    // The medial head of triceps, with its derived 85 mm fibres (round P17,
    // R14a2), has a tendon of 20.3 mm, as the chapter says (a few
    // millimetres with the 114 mm fibres before). Re-pinned in Q1
    // (2026-11-29): 23.7 mm before passive round M1 set the triceps at its
    // measured operating length, 0.789 at 10°; 25.0 mm before joint round 16
    // extended the olecranon, on which its insertion lies.
    let medial = parameters("triceps_medial")?.tendon_slack_length;
    // Elbow round E4 (re-pinned, model-own): 21.5 mm, the triceps wrapping
    // the olecranon on the ulna (20.3 mm before).
    assert!((medial - 0.0215).abs() < 0.00005, "{medial}");
    // The middle part of pectoralis major has the largest force of any path.
    let strongest = arm
        .model
        .muscles()
        .iter()
        .max_by(|a, b| {
            a.parameters
                .max_isometric_force
                .total_cmp(&b.parameters.max_isometric_force)
        })
        .ok_or("no muscles")?;
    assert_eq!(strongest.name, "pectoralis_major_sternocostal");
    Ok(())
}
