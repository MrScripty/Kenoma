//! The chapter "Nerves that slide" (`book/src/arm/nerves.md`) and its
//! laboratory `nerve-bed`.
//!
//! Every number the chapter quotes about the model is measured here from
//! the model as it is built (`biomech_arm::nerves`, `models/arm/nerves/`),
//! formatted as the chapter prints it, and looked for in the chapter's text,
//! so that a change to the model shows which sentence has to change with it.
//! The measured comparisons themselves (with their bands) are held by
//! `crates/biomech_arm/tests/nerves.rs`; this file pins the quotes.
//!
//! ```text
//! cargo test -p biomech_labs --test arm_nerves -- --nocapture
//! ```

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::nerves::{Bed, BedCondition, NerveFile, NerveSet, NerveState};
use biomech_arm::Arm;
use biomech_labs::view::Frame;
use biomech_labs::{create, Lab};
use nalgebra::{DVector, Vector3};

type Found<T> = Result<T, Box<dyn Error>>;
type TestResult = Found<()>;

/// The text of a chapter of the book.
fn chapter(path: &str) -> Found<String> {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../book/src")
        .join(path);
    Ok(std::fs::read_to_string(file)?)
}

/// A number as the chapters print it: fixed decimals and the minus sign.
fn fixed(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}").replace('-', "−")
}

/// Asserts that every quote is in the chapter; prints them all first.
fn check_quotes(path: &str, quotes: &[(&str, String)]) -> TestResult {
    let text = chapter(path)?;
    for (what, quote) in quotes {
        println!("{what:70} {quote}");
    }
    let missing: Vec<String> = quotes
        .iter()
        .filter(|(_, quote)| !text.contains(quote.as_str()))
        .map(|(what, quote)| format!("{what}: `{quote}`"))
        .collect();
    assert!(
        missing.is_empty(),
        "{path} does not quote:\n{}",
        missing.join("\n")
    );
    Ok(())
}

fn arm() -> Found<Arm> {
    Ok(Arm::atlas(Tendon::Rigid)?)
}

/// The reference pose with the named coordinates set (degrees).
fn pose(arm: &Arm, set: &[(&str, f64)]) -> Found<DVector<f64>> {
    let mut q = arm.reference_pose();
    for (name, degrees) in set {
        q[arm.coordinate(name).ok_or("not a coordinate of the arm")?] = degrees.to_radians();
    }
    Ok(q)
}

/// The nerves followed from the reference pose through `poses` in turn.
fn follow(nerves: &NerveSet, arm: &Arm, poses: &[&[(&str, f64)]]) -> Found<Vec<NerveState>> {
    let mut motion = nerves.motion();
    poses
        .iter()
        .map(|p| Ok(motion.move_to(arm, &pose(arm, p)?)?))
        .collect()
}

/// The change of the nerve's slide through a station between two states, mm.
fn slide(states: &[NerveState], line: &str, station: &str) -> Found<f64> {
    let at = |s: &NerveState| -> Found<f64> {
        Ok(s.line(line)
            .and_then(|l| l.station(station))
            .ok_or("not a station")?
            .excursion)
    };
    Ok((at(&states[1])? - at(&states[0])?) * 1e3)
}

/// The change of the strain between two stations, %.
fn segment(states: &[NerveState], line: &str, from: &str, to: &str) -> Found<f64> {
    let at = |s: &NerveState| -> Found<f64> {
        Ok(s.line(line)
            .ok_or("not a line")?
            .strain_between_stations(from, to)
            .ok_or("not stations of the line")?)
    };
    Ok(100.0 * (at(&states[1])? - at(&states[0])?))
}

/// The gravity moment of the forearm and hand about the elbow with the
/// forearm horizontal (N·m), from the skeleton's potential energy.
fn gravity_moment(arm: &Arm) -> Found<f64> {
    let e = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let q = pose(arm, &[("elbow_flexion", 90.0)])?;
    let h = 1e-6;
    let (mut up, mut down) = (q.clone(), q.clone());
    up[e] += h;
    down[e] -= h;
    let skeleton = arm.model.skeleton();
    Ok(((skeleton.potential_energy(&up)? - skeleton.potential_energy(&down)?) / (2.0 * h)).abs())
}

const STRUTHERS: &str = "arcade of Struthers";
const TUNNEL: &str = "cubital tunnel (Osborne's band)";
const FCU: &str = "between the heads of flexor carpi ulnaris";
const PALMAR: &str = "palmar cutaneous branch origin";
const FDS: &str = "arch of flexor digitorum superficialis";
const UPPER: &str = "medial bicipital groove, with the brachial artery";

#[test]
fn the_chapter_quotes_the_model() -> TestResult {
    let arm = arm()?;
    let file = NerveFile::atlas()?;
    let nerves = NerveSet::atlas(&arm)?;
    let cadaver = NerveSet::atlas(&arm)?.in_condition(BedCondition::Cadaver);
    let free = NerveSet::atlas(&arm)?.with_bed(Bed::FRICTIONLESS);
    let law = nerves.law();
    let mut quotes: Vec<(&str, String)> = Vec::new();

    // The lines and the law.
    let names: Vec<&str> = nerves.line_names().collect();
    assert_eq!(names.len(), 8);
    quotes.push(("number of lines", "eight lines".into()));
    quotes.push((
        "toe scale A, kPa",
        format!("{} kPa", fixed(law.toe_scale / 1e3, 3)),
    ));
    quotes.push(("toe rate B", fixed(law.toe_rate, 2)));
    quotes.push((
        "stress at the toe's end, MPa",
        format!("{} MPa", fixed(law.toe_stress() / 1e6, 2)),
    ));
    quotes.push((
        "stress in situ, kPa",
        format!("{} kPa", fixed(law.stress(law.in_situ_strain) / 1e3, 1)),
    ));
    let reference = nerves.state(&arm, &arm.reference_pose())?;
    for (line, decimals) in [("median", 2), ("ulnar", 2), ("musculocutaneous", 3)] {
        let t = reference
            .line(line)
            .and_then(|l| l.tension)
            .ok_or("no tension")?;
        quotes.push(("tension in situ, N", format!("{} N", fixed(t, decimals))));
    }
    // The held cylinders at the elbow.
    let radius = |line: &str| -> Found<f64> {
        Ok(file
            .lines
            .iter()
            .find(|l| l.name == line)
            .and_then(|l| l.wraps.first())
            .ok_or("no wrap")?
            .radius
            * 1e3)
    };
    let (median_r, ulnar_r) = (radius("median")?, radius("ulnar")?);
    quotes.push((
        "median held radius, mm",
        format!("{} mm", fixed(median_r, 1)),
    ));
    quotes.push(("ulnar held radius, mm", format!("{} mm", fixed(ulnar_r, 1))));
    // The beds.
    let (living, dead) = (nerves.bed(), cadaver.bed());
    quotes.push((
        "living bed, N/m",
        format!("{} N/m", fixed(living.resistance, 2)),
    ));
    quotes.push((
        "cadaver bed, N/m",
        format!("{} N/m", fixed(dead.resistance, 1)),
    ));
    quotes.push((
        "slip to the limit, mm",
        format!("{} mm", fixed(living.slip_to_limit * 1e3, 0)),
    ));

    // The worked example: the ulnar nerve over a 90° bend, frictionless.
    let bend = |n: &NerveSet| {
        follow(
            n,
            &arm,
            &[&[("elbow_flexion", 0.0)], &[("elbow_flexion", 90.0)]],
        )
    };
    let f = bend(&free)?;
    let (start, end) = (
        f[0].line("ulnar").ok_or("no ulnar")?,
        f[1].line("ulnar").ok_or("no ulnar")?,
    );
    let wrap = ulnar_r * std::f64::consts::FRAC_PI_2;
    quotes.push(("ulnar wrap r × π/2, mm", format!("{} mm", fixed(wrap, 1))));
    quotes.push((
        "ulnar line's lengthening 0 → 90°, mm",
        format!("{} mm", fixed((end.length - start.length) * 1e3, 1)),
    ));
    quotes.push((
        "ulnar line's slack length, mm",
        format!("{} mm", fixed(start.rest_length * 1e3, 0)),
    ));
    let free_strain = 100.0 * (end.strain - start.strain);
    quotes.push((
        "ulnar whole-line strain 0 → 90°, frictionless, %",
        format!("{} %", fixed(free_strain, 2)),
    ));
    quotes.push((
        "ulnar Struthers–tunnel, frictionless, %",
        format!("{} %", fixed(segment(&f, "ulnar", STRUTHERS, TUNNEL)?, 2)),
    ));
    let tied = start
        .station(FCU)
        .zip(start.station(STRUTHERS))
        .map(|(a, b)| (a.reference_arc - b.reference_arc) * 1e3)
        .ok_or("no stations")?;
    quotes.push((
        "Struthers to the FCU heads, mm",
        format!("{} mm", fixed(tied, 0)),
    ));
    quotes.push((
        "tied strain, wrap over that span, %",
        format!("{} %", fixed(100.0 * wrap / tied, 0)),
    ));
    let l = bend(&nerves)?;
    quotes.push((
        "ulnar Struthers–tunnel, living, %",
        format!("{} %", fixed(segment(&l, "ulnar", STRUTHERS, TUNNEL)?, 2)),
    ));
    let c = bend(&cadaver)?;
    quotes.push((
        "ulnar Struthers–tunnel, cadaver, % (mihata2025 9.3 ± 2.6)",
        format!("{} %", fixed(segment(&c, "ulnar", STRUTHERS, TUNNEL)?, 2)),
    ));

    // The median nerve, elbow 90° → 0°.
    let straighten = |n: &NerveSet| {
        follow(
            n,
            &arm,
            &[&[("elbow_flexion", 90.0)], &[("elbow_flexion", 0.0)]],
        )
    };
    let fm = straighten(&free)?;
    let lm = straighten(&nerves)?;
    quotes.push((
        "median distal forearm, frictionless, mm",
        format!("{} mm", fixed(slide(&fm, "median", PALMAR)?.abs(), 2)),
    ));
    quotes.push((
        "median distal forearm, living, mm (tomazin2026 3.8 ± 1.2)",
        format!("{} mm", fixed(slide(&lm, "median", PALMAR)?.abs(), 2)),
    ));
    quotes.push((
        "median upper arm, living, mm (dilley2003 up to 10.4)",
        format!("{} mm", fixed(slide(&lm, "median", UPPER)?.abs(), 2)),
    ));
    let whole = |s: &[NerveState]| -> Found<f64> {
        Ok(100.0 * (s[1].line("median").ok_or("")?.strain - s[0].line("median").ok_or("")?.strain))
    };
    quotes.push((
        "median whole-line strain, elbow 90 → 0, %",
        format!("{} %", fixed(whole(&lm)?, 2)),
    ));

    // The like-for-like replacement: forearm strain for 40° of wrist
    // extension, as Dilley's group measures it.
    let wrist = |n: &NerveSet| follow(n, &arm, &[&[], &[("wrist_flexion", -40.0)]]);
    let gauge = |s: &[NerveState]| -> Found<(f64, f64)> {
        let first = s[0].line("median").ok_or("no median")?;
        let apart = (first.station(PALMAR).ok_or("")?.reference_arc
            - first.station(FDS).ok_or("")?.reference_arc)
            * 1e3;
        Ok((
            100.0 * (slide(s, "median", PALMAR)? - slide(s, "median", FDS)?) / apart,
            apart,
        ))
    };
    let (living_strain, apart) = gauge(&wrist(&nerves)?)?;
    let (free_wrist, _) = gauge(&wrist(&free)?)?;
    quotes.push(("gauge length, mm", format!("{} mm", fixed(apart, 1))));
    quotes.push((
        "forearm strain, wrist 40° extension, living, % (dilley2003 1.1, SEM 0.2)",
        format!("{} %", fixed(living_strain, 2)),
    ));
    quotes.push((
        "forearm strain, wrist 40° extension, frictionless, %",
        format!("{} %", fixed(free_wrist, 2)),
    ));

    // Novak's cadaver excursions above the epicondyle, 0° → 140°.
    let flex = follow(
        &cadaver,
        &arm,
        &[&[("elbow_flexion", 0.0)], &[("elbow_flexion", 140.0)]],
    )?;
    let at = |s: &NerveState, back: f64| cadaver.excursion_beyond(s, "ulnar", TUNNEL, -back);
    let three = (at(&flex[1], 0.03)? - at(&flex[0], 0.03)?) * 1e3;
    let fourteen = (at(&flex[1], 0.14)? - at(&flex[0], 0.14)?) * 1e3;
    quotes.push((
        "ulnar 3 cm above, cadaver, mm (novak2012 7 ± 3)",
        format!("{} mm", fixed(three.abs(), 2)),
    ));
    quotes.push((
        "ulnar 14 cm above, cadaver, mm (novak2012 2 ± 2)",
        format!("{} mm", fixed(fourteen.abs(), 2)),
    ));
    let ulnar = flex[1].line("ulnar").ok_or("no ulnar")?;
    let tension = ulnar.tension.ok_or("no tension")?;
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let gravity = gravity_moment(&arm)?;
    let share = 100.0 * ulnar.moments.as_ref().ok_or("no moments")?[elbow].abs() / gravity;
    quotes.push((
        "ulnar tension at 140°, cadaver, N",
        format!("{} N", fixed(tension, 2)),
    ));
    quotes.push((
        "its moment, % of gravity's",
        format!("{} %", fixed(share, 2)),
    ));
    quotes.push(("gravity moment, N·m", format!("{} N·m", fixed(gravity, 2))));

    // The largest moment of any line, living bed, wrist extension to flexion
    // at 90° of elbow flexion (the committed motion where it is largest).
    // Moments about the elbow and the wrist, as the model's own test reads
    // them; the largest local strain beyond in situ of any line.
    let joints: Vec<usize> = ["elbow_flexion", "wrist_flexion", "wrist_deviation"]
        .iter()
        .filter_map(|c| arm.coordinate(c))
        .collect();
    let mut motion = nerves.motion();
    let (mut largest, mut peak) = (0.0_f64, 0.0_f64);
    for i in (0..=80).chain((0..=80).rev()) {
        let state = motion.move_to(
            &arm,
            &pose(
                &arm,
                &[
                    ("elbow_flexion", 90.0),
                    ("wrist_flexion", f64::from(i) - 40.0),
                ],
            )?,
        )?;
        for line in &state.lines {
            peak = peak.max(line.peak_strain_beyond_in_situ);
            if let Some(m) = &line.moments {
                for &j in &joints {
                    largest = largest.max(m[j].abs());
                }
            }
        }
    }
    quotes.push((
        "largest living moment, wrist motion, % of gravity's",
        format!("{} %", fixed(100.0 * largest / gravity, 2)),
    ));
    quotes.push((
        "largest local strain beyond in situ, wrist motion, %",
        format!("{} %", fixed(100.0 * peak, 1)),
    ));
    assert!(nerves
        .thresholds()
        .iter()
        .all(|t| t.strain_beyond_in_situ > peak));

    // The radial division above the flexion axis.
    let ulna = arm.body("ulna").ok_or("no ulna")?;
    let centre = ulna.reference_origin;
    let division = nerves
        .station_position("radial", "division")
        .ok_or("no division")?;
    let styloids =
        0.5 * (landmark("radius", "radial_styloid_tip")? + landmark("ulna", "ulnar_styloid_tip")?);
    let axis = (styloids - centre).normalize();
    quotes.push((
        "radial division above the flexion axis, mm",
        format!("{} mm", fixed(-(division - centre).dot(&axis) * 1e3, 1)),
    ));

    check_quotes("arm/nerves.md", &quotes)
}

const LANDMARKS: &str = include_str!("../../../models/atlas/bodyparts3d/landmarks.json");

/// An atlas landmark in the world frame, metres.
fn landmark(bone: &str, name: &str) -> Found<Vector3<f64>> {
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

/// The lab's readout `label`.
fn readout(frame: &Frame, label: &str) -> Found<f64> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout `{label}`").into())
}

fn lab(settings: &[(&str, f64)]) -> Found<Box<dyn Lab>> {
    let mut lab = create("nerve-bed")?;
    for (control, value) in settings {
        lab.set(control, *value)?;
    }
    Ok(lab)
}

/// Every readout of the lab with these settings, printed.
fn show(settings: &[(&str, f64)]) -> Found<Frame> {
    let started = std::time::Instant::now();
    let frame = lab(settings)?.frame();
    println!("{settings:?} ({:.1} s)", started.elapsed().as_secs_f64());
    for r in &frame.readouts {
        println!("    {:70} {:.3} {}", r.label, r.value, r.unit);
    }
    assert!(frame.notice.is_empty(), "{}", frame.notice);
    Ok(frame)
}

#[test]
fn the_lab_reads_as_the_chapter_says() -> TestResult {
    // The settings of the chapter's steps: line 0 ulnar, 1 median; bed 0
    // frictionless, 1 living, 2 cadaver.
    let steps: [&[(&str, f64)]; 5] = [
        &[],
        &[("bed", 2.0)],
        &[("bed", 2.0), ("bend", 140.0)],
        &[("bed", 1.0)],
        &[("line", 1.0), ("bed", 1.0), ("start", 90.0), ("bend", 0.0)],
    ];
    let mut frames = Vec::new();
    for settings in steps {
        frames.push(show(settings)?);
    }
    let r = |i: usize, label: &str| readout(&frames[i], label);
    let segment = "Strain change, arcade of Struthers to the cubital tunnel";
    let quotes = vec![
        (
            "1: lengthening",
            format!(
                "{} mm",
                fixed(r(0, "Whole nerve: lengthening since the start")?, 1)
            ),
        ),
        (
            "1: segment, frictionless",
            format!("{} %", fixed(r(0, segment)?, 2)),
        ),
        (
            "2: segment, cadaver",
            format!("{} %", fixed(r(1, segment)?, 2)),
        ),
        (
            "3: 3 cm, cadaver 140°",
            format!(
                "{} mm",
                fixed(r(2, "Slide 3 cm above the cubital tunnel")?, 2)
            ),
        ),
        (
            "3: 14 cm, cadaver 140°",
            format!(
                "{} mm",
                fixed(r(2, "Slide 14 cm above the cubital tunnel")?, 2)
            ),
        ),
        (
            "4: segment, living",
            format!("{} %", fixed(r(3, segment)?, 2)),
        ),
        (
            "5: median distal forearm, living",
            format!(
                "{} mm",
                fixed(
                    r(4, "Slide at the palmar branch's origin (distal forearm)")?,
                    2
                )
            ),
        ),
    ];
    // The worked example through the lab: the frictionless strain is the
    // same everywhere along the line.
    assert!((r(0, segment)? - r(0, "Whole nerve: strain change since the start")?).abs() < 1e-6);
    check_quotes("arm/nerves.md", &quotes)
}

#[test]
fn the_lab_plays_through_a_full_bend_and_back() -> TestResult {
    // Independent check: frictionless rings hold nothing, so after the full
    // bend and back the nerve is where it started; the cadaver bed keeps
    // part of its slip.
    for (bed, returns) in [(0.0, true), (2.0, false)] {
        let mut lab = lab(&[("bed", bed)])?;
        let before = readout(&lab.frame(), "Slide at the cubital tunnel")?;
        for _ in 0..600 {
            lab.advance(1.0 / 60.0)?;
        }
        let frame = lab.frame();
        let after = readout(&frame, "Slide at the cubital tunnel")?;
        println!("bed {bed}: slide at the tunnel {before:.3} mm, after the sweep {after:.3} mm");
        assert_eq!(readout(&frame, "Elbow bend")?, 90.0);
        assert_eq!((after - before).abs() < 1e-6, returns, "{before} {after}");
    }
    Ok(())
}
