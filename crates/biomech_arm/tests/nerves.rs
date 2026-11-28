//! Nerves round 1 (R18a): the arm's nerves as tension-only lines sliding
//! through rings (`biomech_arm::nerves`), checked against R18a's measured
//! landmarks and its validation targets (section 7), and run on the
//! committed motions: the recorded tissue curl, the line model's 2 kg curl
//! and its wrist motions with a held weight.
//!
//! Every comparison with a measurement names its source, its subjects and
//! the motion, and is like for like where the paper allows (the pose the
//! paper used is set; the quantity the paper measured is computed). A
//! comparison the model fails is left failing.
//!
//! ```text
//! cargo test -p biomech_arm --test nerves -- --nocapture
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech::task::minimum_jerk;
use biomech_arm::nerves::{NerveSet, NerveState};
use biomech_arm::tissue_recording::Recording;
use biomech_arm::Arm;
use common::TestResult;
use nalgebra::{DVector, Vector3};

const RECORDED_CURL: &[u8] = include_bytes!("../../../models/arm/recordings/elbow-curl.kenrun");
const LANDMARKS: &str = include_str!("../../../models/atlas/bodyparts3d/landmarks.json");

fn arm() -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::atlas(Tendon::Rigid)?)
}

type Found<T> = Result<T, Box<dyn Error>>;

/// The reference pose with the named coordinates set (degrees).
fn pose(arm: &Arm, set: &[(&str, f64)]) -> Found<DVector<f64>> {
    let mut q = arm.reference_pose();
    for (name, degrees) in set {
        q[arm.coordinate(name).ok_or("not a coordinate of the arm")?] = degrees.to_radians();
    }
    Ok(q)
}

fn state(nerves: &NerveSet, arm: &Arm, set: &[(&str, f64)]) -> Result<NerveState, Box<dyn Error>> {
    Ok(nerves.state(arm, &pose(arm, set)?)?)
}

/// A line's strain from slack.
fn strain(s: &NerveState, line: &str) -> Found<f64> {
    Ok(s.line(line).ok_or("not a nerve line")?.strain)
}

/// The nerve's slide through a station (m).
fn excursion(s: &NerveState, line: &str, station: &str) -> Found<f64> {
    Ok(s.line(line)
        .and_then(|l| l.station(station))
        .ok_or("not a station")?
        .excursion)
}

/// An atlas landmark in the world frame, metres.
fn landmark(bone: &str, name: &str) -> Result<Vector3<f64>, Box<dyn Error>> {
    let all: serde_json::Value = serde_json::from_str(LANDMARKS)?;
    let found = all["landmarks"]
        .as_array()
        .ok_or("no landmarks")?
        .iter()
        .find(|l| l["bone"] == bone && l["landmark"] == name)
        .ok_or("no such landmark")?;
    let p: Vec<f64> = serde_json::from_value(found["release4_mesh_m"].clone())?;
    Ok(Vector3::new(-p[1], p[2], -p[0]))
}

/// R18a's forearm axis: the elbow centre to the mid-styloid point.
/// The elbow centre, the unit forearm axis and the forearm's length.
type Axis = (Vector3<f64>, Vector3<f64>, f64);

fn forearm_axis(arm: &Arm) -> Found<Axis> {
    let centre = arm.body("ulna").ok_or("no ulna")?.reference_origin;
    let mid =
        0.5 * (landmark("radius", "radial_styloid_tip")? + landmark("ulna", "ulnar_styloid_tip")?);
    let along = mid - centre;
    Ok((centre, along.normalize(), along.norm()))
}

#[test]
fn every_line_carries_the_in_situ_strain_in_the_reference_pose() -> TestResult {
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let s = nerves.state(&arm, &arm.reference_pose())?;
    assert_eq!(s.lines.len(), 8);
    for line in &s.lines {
        assert!(
            (line.strain - 0.08).abs() < 1e-9,
            "{}: {}",
            line.name,
            line.strain
        );
        assert!(line.strain_beyond_in_situ.abs() < 1e-9);
        for station in &line.stations {
            assert!(
                station.excursion.abs() < 1e-9,
                "{} {}",
                line.name,
                station.name
            );
        }
    }
    Ok(())
}

#[test]
fn the_corrected_landmarks_lie_where_the_measurements_put_them() -> TestResult {
    // The builder's corrections (R18a 2.3-2.4), read back from the model:
    // each fixed point at its measured distance from its bony landmark.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let at = |line: &str, station: &str| -> Found<Vector3<f64>> {
        Ok(nerves
            .station_position(line, station)
            .ok_or("not a station")?)
    };
    let me = landmark("humerus", "medial_epicondyle")?;
    let le = landmark("humerus", "lateral_epicondyle")?;
    let (centre, axis, length) = forearm_axis(&arm)?;
    let level = |p: Vector3<f64>| (p - centre).dot(&axis);
    let iel = 0.5 * (level(me) + level(le));
    let mm = 1e-3;
    // FDS arch 75 mm from the medial epicondyle (caetano2018fds).
    let fds = at("median", "arch of flexor digitorum superficialis")?;
    assert!(((fds - me).norm() - 75.0 * mm).abs() < 0.1 * mm);
    // Arcade of Struthers 48.2 mm from it (patra2026).
    let struthers = at("ulnar", "arcade of Struthers")?;
    assert!(((struthers - me).norm() - 48.2 * mm).abs() < 0.1 * mm);
    // Anterior interosseous origin 47.1 mm below the inter-epicondylar line
    // (ankolekar2021 and caetano2018ain, pooled); the annotation put it
    // 5.5 mm below the flexion axis.
    let ain = at("median", "anterior interosseous origin")?;
    assert!((level(ain) - iel - 47.1 * mm).abs() < 0.1 * mm);
    // Palmar cutaneous branch 48.6 mm above the crease (contimica2016) and
    // the dorsal ulnar branch 51 mm above (root2013), from the mid-styloid
    // level.
    let palmar = at("median", "palmar cutaneous branch origin")?;
    assert!((length - level(palmar) - 48.6 * mm).abs() < 0.1 * mm);
    let dorsal = at("ulnar", "dorsal cutaneous branch origin")?;
    assert!((length - level(dorsal) - 51.0 * mm).abs() < 0.1 * mm);
    // Arcade of Frohse 22 mm below the radiocapitellar joint, itself 11.7 mm
    // below the flexion axis (qawasmi2025pin).
    let frohse = at("posterior_interosseous", "arcade of Frohse")?;
    assert!((level(frohse) - 33.7 * mm).abs() < 0.1 * mm);
    // Superficial radial emergence 85.9 mm above the radial styloid
    // (samarakoon2011, folberg2009, pooled).
    let rs = level(landmark("radius", "radial_styloid_tip")?);
    let emergence = at(
        "superficial_radial",
        "emergence between brachioradialis and ECRL",
    )?;
    assert!((rs - level(emergence) - 85.9 * mm).abs() < 0.1 * mm);
    // The radial division at the subject-weighted mean of qawasmi2025pin
    // (6.7 mm distal of the axis, n 29) and theeuwes2017 (20.9 mm above the
    // medial epicondyle, n 20).
    let division = at("radial", "division")?;
    let expected = (29.0 * 6.7 * mm + 20.0 * (level(me) - 20.9 * mm)) / 49.0;
    assert!((level(division) - expected).abs() < 0.1 * mm);
    Ok(())
}

/// The change in excursion at a station between two poses, mm.
fn slide(
    nerves: &NerveSet,
    arm: &Arm,
    line: &str,
    station: &str,
    from: &[(&str, f64)],
    to: &[(&str, f64)],
) -> Result<f64, Box<dyn Error>> {
    let a = excursion(&state(nerves, arm, from)?, line, station)?;
    let b = excursion(&state(nerves, arm, to)?, line, station)?;
    Ok((b - a) * 1e3)
}

#[test]
fn median_excursion_in_the_distal_forearm_with_elbow_extension() -> TestResult {
    // tomazin2026 (full): 3.8 ± 1.2 mm (SD), passive elbow extension from
    // 90° to full extension, 20 healthy adults (13 F, 31.9 y), both arms,
    // ultrasound speckle tracking in the distal forearm. The model's site:
    // the palmar cutaneous branch's origin, 48.6 mm above the wrist crease.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let moved = slide(
        &nerves,
        &arm,
        "median",
        "palmar cutaneous branch origin",
        &[("elbow_flexion", 90.0)],
        &[("elbow_flexion", 0.0)],
    )?;
    println!("median, distal forearm, elbow 90° → 0°: {moved:.2} mm (tomazin2026: 3.8 ± 1.2)");
    assert!((moved.abs() - 3.8).abs() <= 1.2, "{moved:.2} mm");
    Ok(())
}

#[test]
fn median_excursion_in_the_upper_arm_with_elbow_extension() -> TestResult {
    // dilley2003 (abstract): up to 10.4 mm in the upper arm with 90° of
    // elbow extension, in living people, by ultrasound.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let moved = slide(
        &nerves,
        &arm,
        "median",
        "medial bicipital groove, with the brachial artery",
        &[("elbow_flexion", 90.0)],
        &[("elbow_flexion", 0.0)],
    )?;
    println!("median, upper arm, elbow 90° → 0°: {moved:.2} mm (dilley2003: up to 10.4)");
    assert!(moved.abs() <= 10.4, "{moved:.2} mm");
    Ok(())
}

#[test]
fn median_strain_change_over_the_elbow() -> TestResult {
    // dilley2003 (abstract): the median nerve's strain rises 1.0-1.1 % per
    // joint extended, in living people (2.5-3.0 % for the whole limb).
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let bent = strain(&state(&nerves, &arm, &[("elbow_flexion", 90.0)])?, "median")?;
    let straight = strain(&state(&nerves, &arm, &[("elbow_flexion", 0.0)])?, "median")?;
    let change = 100.0 * (straight - bent);
    println!("median strain, elbow 90° → 0°: {change:+.2} % (dilley2003: +1.0 to +1.1)");
    assert!((1.0..=1.1).contains(&change), "{change:.2} %");
    Ok(())
}

#[test]
fn ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion() -> TestResult {
    // mihata2025 (full): the segment from the arcade of Struthers to the
    // cubital tunnel's entrance, 7 fresh-frozen arms (2 F 5 M, 66 y), shoulder
    // at 60° of scapular abduction, forearm supinated, from extension to 90°:
    // strain change 9.3 ± 1.0 % (SEM), i.e. SD 2.6 %. With frictionless rings
    // the model's strain is the same along the line.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let shoulder = ("shoulder_abduction", 60.0);
    let straight = strain(
        &state(&nerves, &arm, &[shoulder, ("elbow_flexion", 0.0)])?,
        "ulnar",
    )?;
    let bent = strain(
        &state(&nerves, &arm, &[shoulder, ("elbow_flexion", 90.0)])?,
        "ulnar",
    )?;
    let change = 100.0 * (bent - straight);
    println!("ulnar strain, elbow 0° → 90°: {change:+.2} % (mihata2025: +9.3 ± 2.6 SD)");
    assert!((change - 9.3).abs() <= 2.6, "{change:.2} %");
    Ok(())
}

#[test]
fn ulnar_excursion_above_the_epicondyle_with_elbow_flexion() -> TestResult {
    // novak2012 (abstract): 11 fresh arms, extension to full flexion: the
    // nerve slid 7 ± 3 mm 3 cm proximal to the medial epicondyle and 2 ± 2 mm
    // 14 cm proximal (about 0 at the epicondyle itself, no spread given).
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let straight = state(&nerves, &arm, &[("elbow_flexion", 0.0)])?;
    let bent = state(&nerves, &arm, &[("elbow_flexion", 140.0)])?;
    let at = |s: &NerveState, back: f64| {
        nerves.excursion_beyond(s, "ulnar", "cubital tunnel (Osborne's band)", -back)
    };
    let three = (at(&bent, 0.03)? - at(&straight, 0.03)?) * 1e3;
    let fourteen = (at(&bent, 0.14)? - at(&straight, 0.14)?) * 1e3;
    let tunnel = (excursion(&bent, "ulnar", "cubital tunnel (Osborne's band)")?
        - excursion(&straight, "ulnar", "cubital tunnel (Osborne's band)")?)
        * 1e3;
    println!(
        "ulnar, elbow 0° → 140°: at the tunnel {tunnel:.2} mm (novak2012: about 0), 3 cm above \
         {three:.2} mm (7 ± 3), 14 cm above {fourteen:.2} mm (2 ± 2)"
    );
    assert!((three.abs() - 7.0).abs() <= 3.0, "3 cm: {three:.2} mm");
    assert!(
        (fourteen.abs() - 2.0).abs() <= 2.0,
        "14 cm: {fourteen:.2} mm"
    );
    Ok(())
}

#[test]
fn reported_comparisons_without_a_spread() -> TestResult {
    // Targets R18a lists whose read gives no spread, or that are cadaver
    // abstracts: printed beside the model, for the report, not asserted.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    // nagashima2022 (full, 6 fresh-frozen, 77 y): +13.2 % 2 cm above the
    // medial epicondyle, elbow 0° → 125° in ULNT3 (shoulder abducted, wrist
    // extended); no spread printed.
    let ulnt3 = [("shoulder_abduction", 90.0), ("wrist_flexion", -60.0)];
    let s0 = state(&nerves, &arm, &[ulnt3[0], ulnt3[1], ("elbow_flexion", 0.0)])?;
    let s1 = state(
        &nerves,
        &arm,
        &[ulnt3[0], ulnt3[1], ("elbow_flexion", 125.0)],
    )?;
    println!(
        "ulnar strain, elbow 0° → 125° (shoulder 90°, wrist 60° extended): {:+.2} % \
         (nagashima2022: +13.2)",
        100.0 * (strain(&s1, "ulnar")? - strain(&s0, "ulnar")?)
    );
    // mihata2025 (full): wrist flexion to extension at 90° of elbow flexion
    // adds 2.8 % to the cubital segment.
    let flexed = state(
        &nerves,
        &arm,
        &[("elbow_flexion", 90.0), ("wrist_flexion", 60.0)],
    )?;
    let extended = state(
        &nerves,
        &arm,
        &[("elbow_flexion", 90.0), ("wrist_flexion", -60.0)],
    )?;
    println!(
        "ulnar strain, wrist 60° flexion → 60° extension at elbow 90°: {:+.2} % (mihata2025: +2.8)",
        100.0 * (strain(&extended, "ulnar")? - strain(&flexed, "ulnar")?)
    );
    // wright1996, wright2001, wright2005 (abstracts, 10 cadaver arms each).
    let elbow = |line: &str, station: &str, from: f64, to: f64| {
        slide(
            &nerves,
            &arm,
            line,
            station,
            &[("elbow_flexion", from)],
            &[("elbow_flexion", to)],
        )
    };
    let wrist = |line: &str, station: &str| {
        slide(
            &nerves,
            &arm,
            line,
            station,
            &[("wrist_flexion", -60.0)],
            &[("wrist_flexion", 65.0)],
        )
    };
    println!(
        "median at the elbow, full elbow motion 0° → 140°: {:.2} mm (wright1996: 12.3)",
        elbow("median", "medial to biceps, above the elbow", 0.0, 140.0)?
    );
    println!(
        "median at the wrist, 60° extension → 65° flexion: {:.2} mm against the radius, \
         {:.2} mm in the carpal tunnel (wright1996: 19.6)",
        wrist("median", "palmar cutaneous branch origin")?,
        wrist("median", "carpal tunnel, proximal")?
    );
    println!(
        "ulnar at the elbow, 10° → 90°: {:.2} mm (wright2001: 5.1)",
        elbow("ulnar", "cubital tunnel (Osborne's band)", 10.0, 90.0)?
    );
    println!(
        "ulnar at the wrist, 60° extension → 65° flexion: {:.2} mm against the ulna, {:.2} mm in \
         Guyon's canal (wright2001: 13.6)",
        wrist("ulnar", "distal forearm, with the ulnar artery")?,
        wrist("ulnar", "Guyon's canal, proximal")?
    );
    println!(
        "radial at the elbow, 10° → 90°: {:.2} mm through the lateral septum, {:.2} mm at the \
         Frohse arcade (wright2005: 8.8)",
        elbow("radial", "through the lateral septum", 10.0, 90.0)?,
        elbow("posterior_interosseous", "arcade of Frohse", 10.0, 90.0)?
    );
    Ok(())
}

/// The gravity moment of the forearm and hand about the elbow with the
/// forearm horizontal (N·m), from the skeleton's potential energy.
fn gravity_moment(arm: &Arm) -> Result<f64, Box<dyn Error>> {
    let e = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let q = pose(arm, &[("elbow_flexion", 90.0)])?;
    let h = 1e-6;
    let (mut up, mut down) = (q.clone(), q.clone());
    up[e] += h;
    down[e] -= h;
    let skeleton = arm.model.skeleton();
    Ok(((skeleton.potential_energy(&up)? - skeleton.potential_energy(&down)?) / (2.0 * h)).abs())
}

/// One motion: its name and its poses.
struct Motion {
    name: &'static str,
    poses: Vec<DVector<f64>>,
}

/// The committed motions: the recorded tissue curl (every frame), and the
/// line model's 2 kg curl and wrist motions (`atlas_lift.rs`,
/// `tendon_friction_motion.rs`) along their minimum-jerk targets, which the
/// tracked runs follow to within 1.5°.
fn committed_motions(arm: &Arm) -> Result<Vec<Motion>, Box<dyn Error>> {
    let recording = Recording::from_bytes(RECORDED_CURL)?;
    let elbow = recording
        .header
        .coordinates
        .iter()
        .position(|c| c == "elbow_flexion")
        .ok_or("the recording has no elbow")?;
    let arm_elbow = arm
        .coordinate("elbow_flexion")
        .ok_or("the arm has no elbow")?;
    let mut motions = vec![Motion {
        name: "tissue curl, recorded (2 kg, 20° → 110°)",
        poses: recording
            .frames
            .iter()
            .map(|f| {
                let mut q = arm.reference_pose();
                q[arm_elbow] = f.q[elbow];
                q
            })
            .collect(),
    }];
    let along = |set: &[(&'static str, f64, f64)]| -> Found<Vec<DVector<f64>>> {
        (0..=50)
            .map(|i| {
                let s = minimum_jerk(i as f64 / 50.0).0;
                let values: Vec<(&str, f64)> = set
                    .iter()
                    .map(|&(name, from, to)| (name, from + (to - from) * s))
                    .collect();
                pose(arm, &values)
            })
            .collect()
    };
    motions.push(Motion {
        name: "line curl (2 kg, 20° → 110°)",
        poses: along(&[("elbow_flexion", 20.0, 110.0)])?,
    });
    motions.push(Motion {
        name: "wrist 40° extension → 40° flexion (elbow 90°, 2 kg)",
        poses: along(&[
            ("elbow_flexion", 90.0, 90.0),
            ("wrist_flexion", -40.0, 40.0),
        ])?,
    });
    motions.push(Motion {
        name: "wrist 40° flexion → 40° extension (elbow 90°, 2 kg)",
        poses: along(&[
            ("elbow_flexion", 90.0, 90.0),
            ("wrist_flexion", 40.0, -40.0),
        ])?,
    });
    motions.push(Motion {
        name: "wrist 15° radial → 25° ulnar deviation (elbow 90°, 2 kg)",
        poses: along(&[
            ("elbow_flexion", 90.0, 90.0),
            ("wrist_deviation", -15.0, 25.0),
        ])?,
    });
    Ok(motions)
}

#[test]
fn the_nerves_on_the_committed_motions() -> TestResult {
    // The outputs on every committed motion, and R18a section 5's claim that
    // a one-way-coupled nerve is acceptable: no line's moment about the elbow
    // or the wrist exceeds 3 % of the forearm's gravity moment.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let gravity = gravity_moment(&arm)?;
    println!("gravity moment of forearm and hand, forearm horizontal: {gravity:.3} N·m");
    let joints: Vec<usize> = ["elbow_flexion", "wrist_flexion", "wrist_deviation"]
        .iter()
        .filter_map(|c| arm.coordinate(c))
        .collect();
    let tunnels = [
        ("ulnar", "arcade of Struthers"),
        ("ulnar", "cubital tunnel (Osborne's band)"),
        ("ulnar", "Guyon's canal, proximal"),
        ("median", "between the heads of pronator teres"),
        ("median", "arch of flexor digitorum superficialis"),
        ("median", "carpal tunnel, proximal"),
        ("posterior_interosseous", "arcade of Frohse"),
        (
            "superficial_radial",
            "emergence between brachioradialis and ECRL",
        ),
    ];
    let mut largest_share: f64 = 0.0;
    for motion in committed_motions(&arm)? {
        println!("\n{} ({} poses)", motion.name, motion.poses.len());
        let states: Vec<NerveState> = motion
            .poses
            .iter()
            .map(|q| nerves.state(&arm, q))
            .collect::<Result<_, _>>()?;
        let first = &states[0];
        for (i, line) in first.lines.iter().enumerate() {
            let beyond: Vec<f64> = states
                .iter()
                .map(|s| s.lines[i].strain_beyond_in_situ)
                .collect();
            let (low, high) = beyond
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
            let slack = states.iter().any(|s| s.lines[i].strain <= 0.0);
            let passed: Vec<&str> = states
                .iter()
                .flat_map(|s| s.lines[i].passed.iter().map(String::as_str))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect();
            let mut moment: f64 = 0.0;
            for s in &states {
                if let Some(m) = &s.lines[i].moments {
                    for &j in &joints {
                        moment = moment.max(m[j].abs());
                    }
                }
            }
            largest_share = largest_share.max(moment / gravity);
            println!(
                "  {:24} strain beyond in situ {:+6.2} to {:+6.2} %{}; largest moment {:.4} N·m \
                 ({:.2} % of gravity's){}",
                line.name,
                100.0 * low,
                100.0 * high,
                if slack { " (goes slack)" } else { "" },
                moment,
                100.0 * moment / gravity,
                if passed.is_empty() {
                    String::new()
                } else {
                    format!("; passes {}", passed.join(", "))
                }
            );
        }
        for (line, station) in tunnels {
            let values: Vec<f64> = states
                .iter()
                .map(|s| excursion(s, line, station))
                .collect::<Found<_>>()?;
            let travel = values.last().copied().unwrap_or(0.0) - values[0];
            let range = values.iter().fold(f64::MIN, |a, &b| a.max(b))
                - values.iter().fold(f64::MAX, |a, &b| a.min(b));
            println!(
                "  excursion {line} at {station}: {:+.2} mm start to end, range {:.2} mm",
                1e3 * travel,
                1e3 * range
            );
        }
    }
    println!(
        "\nlargest nerve moment over all motions: {:.2} % of gravity's",
        100.0 * largest_share
    );
    assert!(largest_share < 0.03, "{:.2} %", 100.0 * largest_share);
    Ok(())
}
