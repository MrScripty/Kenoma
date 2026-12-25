//! The arm's nerves (`biomech_arm::nerves`): tension-only lines held in
//! their beds (nerves round 1, R18a; round 2, R23a), checked against R18a's
//! measured landmarks and its validation targets (section 7), against
//! R23a's one-dimensional results, and run on the committed motions: the
//! recorded tissue curl, the line model's 2 kg curl and its wrist motions
//! with a held weight.
//!
//! Every comparison with a measurement names its source, its subjects and
//! the motion, and is like for like where the paper allows: the paper's
//! pose and motion are set (the bed remembers its slip, so each motion is
//! followed from the reference pose through the paper's start to its end,
//! as R23a's model does), the quantity it measured is computed, and the
//! **bed condition** is the subjects': living for studies of living people,
//! cadaver for cadaver studies (as the joint rigs copy their sources'
//! set-ups). The living bed is the model's default. A comparison the model
//! fails is left failing.
//!
//! ```text
//! cargo test -p biomech_arm --test nerves -- --nocapture
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech::task::minimum_jerk;
use biomech_arm::nerves::ground::reference_surfaces;
use biomech_arm::nerves::{
    Bed, BedCondition, BedLine, BedPoint, Ground, LineState, NerveFile, NerveLaw, NerveSet,
    NerveState, TissueBinding, ATLAS_NERVES_JSON,
};
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_recording::Recording;
use biomech_arm::Arm;
use common::TestResult;
use nalgebra::{DVector, Vector3};

const RECORDED_CURL: &[u8] = include_bytes!("../../../models/arm/recordings/elbow-curl.kenrun");
const LANDMARKS: &str = include_str!("../../../models/atlas/bodyparts3d/landmarks.json");

fn arm() -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::atlas(Tendon::Rigid)?)
}

/// The arm for `mihata2025`'s specimens, whose shoulder blade was screwed to a
/// plate and whose 60° of abduction is glenohumeral: the blade held still.
fn specimen_arm() -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::atlas_as_drawn(Tendon::Rigid)?)
}

type Found<T> = Result<T, Box<dyn Error>>;

/// One pose: the reference pose with the named coordinates set (degrees).
type Pose<'a> = &'a [(&'a str, f64)];

fn pose(arm: &Arm, set: Pose) -> Found<DVector<f64>> {
    let mut q = arm.reference_pose();
    for (name, degrees) in set {
        q[arm.coordinate(name).ok_or("not a coordinate of the arm")?] = degrees.to_radians();
    }
    Ok(q)
}

/// The nerves followed from the reference pose through `poses` in turn; the
/// state at each.
fn follow(nerves: &NerveSet, arm: &Arm, poses: &[Pose]) -> Found<Vec<NerveState>> {
    let mut motion = nerves.motion();
    poses
        .iter()
        .map(|p| Ok(motion.move_to(arm, &pose(arm, p)?)?))
        .collect()
}

/// The nerve's slide through a station (m).
fn excursion(s: &NerveState, line: &str, station: &str) -> Found<f64> {
    Ok(s.line(line)
        .and_then(|l| l.station(station))
        .ok_or("not a station")?
        .excursion)
}

/// The change in excursion at a station from the first to the second
/// state, mm.
fn slide(states: &[NerveState], line: &str, station: &str) -> Found<f64> {
    Ok((excursion(&states[1], line, station)? - excursion(&states[0], line, station)?) * 1e3)
}

/// The change in the strain of the material between two stations, %.
fn segment_strain(states: &[NerveState], line: &str, from: &str, to: &str) -> Found<f64> {
    let at = |s: &NerveState| -> Found<f64> {
        Ok(s.line(line)
            .ok_or("not a line")?
            .strain_between_stations(from, to)
            .ok_or("not stations of the line")?)
    };
    Ok(100.0 * (at(&states[1])? - at(&states[0])?))
}

/// A station's reference arc along its line, m.
fn reference_arc(s: &NerveState, line: &str, station: &str) -> Found<f64> {
    Ok(s.line(line)
        .and_then(|l| l.station(station))
        .ok_or("not a station")?
        .reference_arc)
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
    assert_eq!(nerves.bed(), nerves.bed_for(BedCondition::Living));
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
        assert!(line.peak_strain_beyond_in_situ.abs() < 1e-9);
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
fn every_line_with_a_cross_section_reports_its_tension() -> TestResult {
    // Round 2: the musculocutaneous nerve's cross-section is bae2021's
    // (3.81 mm², the subject-weighted mean of its men and women at the
    // axilla, 107 healthy adults), so it reports its tension. The anterior
    // interosseous and axillary nerves have no registered cross-section.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let s = nerves.state(&arm, &arm.reference_pose())?;
    let in_situ = nerves.law().stress(0.08);
    for line in &s.lines {
        println!(
            "{:24} tension in the reference pose {}",
            line.name,
            line.tension
                .map_or("not reported (no cross-section)".into(), |t| format!(
                    "{t:.3} N"
                ))
        );
    }
    let mcn = s.line("musculocutaneous").ok_or("no musculocutaneous")?;
    let t = mcn
        .tension
        .ok_or("the musculocutaneous nerve reports no tension")?;
    assert!((t - 3.81e-6 * in_situ).abs() < 1e-9, "{t}");
    assert!(mcn.moments.is_some());
    for name in ["anterior_interosseous", "axillary"] {
        assert!(s.line(name).ok_or("no line")?.tension.is_none(), "{name}");
    }
    Ok(())
}

#[test]
fn the_corrected_landmarks_lie_where_the_measurements_put_them() -> TestResult {
    // The builder's corrections (R18a 2.3-2.4, R23a 4.3), read back from the
    // model: each fixed point at its measured distance from its bony
    // landmark.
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
    // The radial division at the subject-weighted mean of the three series
    // read in full (R23a 4.3): qawasmi2025pin (6.7 mm distal of the axis,
    // n 29, fresh), theeuwes2017 (20.9 mm above the medial epicondyle, n 20,
    // soft-embalmed) and caetano2020rb (12 mm above the intercondylar line,
    // n 30, glycerin-formaldehyde). R23a: 13.2 mm above the axis.
    let division = at("radial", "division")?;
    let expected =
        (29.0 * 6.7 * mm + 20.0 * (level(me) - 20.9 * mm) + 30.0 * (iel - 12.0 * mm)) / 79.0;
    println!(
        "radial division {:.2} mm distal of the flexion axis (R23a: -13.2)",
        level(division) / mm
    );
    assert!((level(division) - expected).abs() < 0.1 * mm);
    assert!((expected / mm + 13.2).abs() < 0.05, "{}", expected / mm);
    Ok(())
}

// ------------------------------------------------------------------ living comparisons

#[test]
fn median_excursion_in_the_distal_forearm_with_elbow_extension() -> TestResult {
    // tomazin2026 (full): 3.8 ± 1.2 mm (SD), passive elbow extension from
    // 90° to full extension, 20 healthy adults (13 F, 31.9 y), both arms,
    // ultrasound speckle tracking in the distal forearm. Living bed. The
    // model's site: the palmar cutaneous branch's origin, 48.6 mm above the
    // wrist crease.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let states = follow(
        &nerves,
        &arm,
        &[&[("elbow_flexion", 90.0)], &[("elbow_flexion", 0.0)]],
    )?;
    let moved = slide(&states, "median", "palmar cutaneous branch origin")?;
    println!(
        "median, distal forearm, elbow 90° → 0°, living: {moved:.2} mm (tomazin2026: 3.8 ± 1.2; \
         R23a 1-D: 3.82)"
    );
    assert!((moved.abs() - 3.8).abs() <= 1.2, "{moved:.2} mm");
    Ok(())
}

#[test]
fn median_excursion_in_the_upper_arm_with_elbow_extension() -> TestResult {
    // dilley2003 (abstract): up to 10.4 mm in the upper arm with 90° of
    // elbow extension, in living people, by ultrasound. Living bed.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let states = follow(
        &nerves,
        &arm,
        &[&[("elbow_flexion", 90.0)], &[("elbow_flexion", 0.0)]],
    )?;
    let moved = slide(
        &states,
        "median",
        "medial bicipital groove, with the brachial artery",
    )?;
    println!(
        "median, upper arm, elbow 90° → 0°, living: {moved:.2} mm (dilley2003: up to 10.4; \
         R23a 1-D: 5.18)"
    );
    assert!(moved.abs() <= 10.4, "{moved:.2} mm");
    let whole = 100.0
        * (states[1].line("median").ok_or("no median")?.strain
            - states[0].line("median").ok_or("no median")?.strain);
    println!(
        "median whole-line strain change, elbow 90° → 0°, living: {whole:+.2} % (no measurement: \
         printed only; R23a 1-D: 2.21)"
    );
    Ok(())
}

#[test]
fn median_forearm_strain_with_wrist_extension() -> TestResult {
    // dilley2003 (abstract, read through QxMD; R23a section 3): in living
    // healthy people, 40° of wrist extension added 1.1 % (SEM 0.2) to the
    // median nerve's strain in the forearm, measured by ultrasound as the
    // group measures strain (julius2004, full): the difference between the
    // nerve's movements at two forearm sites over their distance apart.
    //
    // This replaces round 1's target "median strain change over the elbow,
    // 1.0-1.1 %", which compared unlike conditions: Dilley's 1.0-1.1 % are
    // forearm strains for wrist extension and for shoulder abduction, while
    // the model's number was the whole line's strain for elbow extension
    // (Dilley gives only an excursion for the elbow). Here the model is
    // measured the same way: its excursions at the FDS arch and at the
    // palmar branch's origin (both in the forearm, on the radius and ulna,
    // which do not move against each other here), over their distance, for
    // the wrist from neutral to 40° extension at the reference elbow (Dilley's
    // arm posture is not in the abstract). Living bed. The band is ± SEM
    // until the full text gives n: stricter than ± SD, so nothing is
    // loosened.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?;
    let states = follow(&nerves, &arm, &[&[], &[("wrist_flexion", -40.0)]])?;
    let (proximal, distal) = (
        "arch of flexor digitorum superficialis",
        "palmar cutaneous branch origin",
    );
    let apart = (reference_arc(&states[0], "median", distal)?
        - reference_arc(&states[0], "median", proximal)?)
        * 1e3;
    let strain =
        100.0 * (slide(&states, "median", distal)? - slide(&states, "median", proximal)?) / apart;
    let frictionless = {
        let free = NerveSet::atlas(&arm)?.with_bed(Bed::FRICTIONLESS);
        let s = follow(&free, &arm, &[&[], &[("wrist_flexion", -40.0)]])?;
        100.0 * (slide(&s, "median", distal)? - slide(&s, "median", proximal)?) / apart
    };
    println!(
        "median forearm strain, wrist 0° → 40° extension, living: {strain:+.2} % over {apart:.1} mm \
         (dilley2003: +1.1, SEM 0.2; frictionless {frictionless:+.2}; R23a 1-D: 1.09, \
         frictionless 1.02)"
    );
    assert!((strain - 1.1).abs() <= 0.2, "{strain:.2} %");
    Ok(())
}

// ------------------------------------------------------------------ cadaver comparisons

/// The station of the ulnar line where `mihata2025`'s specimens are taken to
/// have been cut (judgement): "upper extremities from the scapula to the
/// fingers" keep the cords, which lie lateral to the first rib behind the
/// coracoid process, and not the roots and trunks medial to it.
const MIHATA_CUT: &str = "medial cord";

/// `mihata2025`'s specimen: the ulnar line cut at [`MIHATA_CUT`] in the
/// cadaver bed, with no bed from 30 mm above the arcade of Struthers to the
/// cubital tunnel (the stretch its methods expose), and the arcade's and the
/// tunnel's reference arcs.
fn mihata_specimen(arm: &Arm) -> Found<(NerveSet, f64, f64)> {
    let file = NerveFile::atlas()?;
    let cut =
        NerveSet::on(arm, &file.cut_at("ulnar", MIHATA_CUT)?)?.in_condition(BedCondition::Cadaver);
    let struthers = cut
        .station_arc("ulnar", "arcade of Struthers")
        .ok_or("no Struthers")?;
    let tunnel = cut.station_arc("ulnar", MIHATA_TUNNEL).ok_or("no tunnel")?;
    Ok((
        cut.opened("ulnar", struthers - 0.03, tunnel)?,
        struthers,
        tunnel,
    ))
}

const MIHATA_TUNNEL: &str = "cubital tunnel (Osborne's band)";

/// `mihata2025`'s mounting: 60° of glenohumeral abduction in the scapular
/// plane (the model's shoulder abduction, judged the nearest coordinate).
const MIHATA_SHOULDER: (&str, f64) = ("shoulder_abduction", 60.0);

/// "Maximum forearm supination, and maximum wrist extension" (Discussion;
/// Table 3's footnote "forearm supinated and wrist extended"): the model's
/// range ends, −85° of pronation (`cdc-normal-rom`) and −79° of wrist
/// flexion (`moromizato2016`), living ranges standing for the specimens'.
const FULL_SUPINATION: (&str, f64) = ("forearm_pronation", -85.0);
const FULL_EXTENSION: (&str, f64) = ("wrist_flexion", -79.0);
/// The other range ends in `arm.json`: +76.9° of pronation
/// (`cdc-normal-rom`) and +87.0° of wrist flexion (`moromizato2016`).
const FULL_PRONATION: (&str, f64) = ("forearm_pronation", 76.9);
const FULL_FLEXION: (&str, f64) = ("wrist_flexion", 87.0);

/// The Struthers–tunnel strain from slack, %.
fn mihata_strain(state: &NerveState) -> Found<f64> {
    Ok(100.0
        * state
            .line("ulnar")
            .ok_or("no ulnar")?
            .strain_between_stations("arcade of Struthers", MIHATA_TUNNEL)
            .ok_or("no gauge")?)
}

/// The strain from slack (%) of the ulnar material between reference arcs
/// `from` and `to`.
fn ulnar_strain_between(state: &NerveState, from: f64, to: f64) -> Found<f64> {
    Ok(100.0
        * state
            .line("ulnar")
            .ok_or("no ulnar")?
            .strain_between(from, to)
            .ok_or("off the line")?)
}

/// The reference arc of the nerve material lying at bed arc `bed_arc` in
/// `line`'s state: where a bead sutured there sits on the nerve.
fn material_at(line: &LineState, bed_arc: f64) -> Found<f64> {
    let material = |p: &BedPoint| p.arc + p.excursion;
    for pair in line.profile.windows(2) {
        let (a, b) = (material(&pair[0]), material(&pair[1]));
        if b > a && (a..=b).contains(&bed_arc) {
            let t = (bed_arc - a) / (b - a);
            return Ok(pair[0].reference_arc + t * (pair[1].reference_arc - pair[0].reference_arc));
        }
    }
    Err("the bead lies off the line".into())
}

/// Values as a comma-separated list with signs.
fn listed(values: &[f64], decimals: usize) -> String {
    values
        .iter()
        .map(|v| format!("{v:+.decimals$}"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[test]
fn ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion() -> TestResult {
    // mihata2025 (full; methods re-read for rounds 2 and 3 and by R31a from
    // PMC12151652): the segment from the arcade of Struthers to the cubital
    // tunnel's entrance, 7 fresh-frozen "upper extremities from the scapula
    // to the fingers" (2 F 5 M, 66.4 ± 1.6 y SEM), the scapula screwed to a
    // plate at 60° of glenohumeral abduction in the scapular plane and the
    // humerus by two screws through its midshaft, elbow from extension to
    // 90° with the forearm supinated and the wrist extended (Table 3): strain
    // change 9.3 ± 1.0 % (SEM), i.e. SD 2.6 %. Cadaver bed (R23a 3.4).
    //
    // Like for like: the specimen's condition is built (rounds 3 and 4). Its
    // ulnar nerve had no spinal root: the line is cut at the medial cord
    // (`MIHATA_CUT`, judged), free there. The shoulder is set to 60° of
    // abduction. The methods expose the nerve from "3 cm proximal to the
    // arcade of Struthers" "along the septum" to the tunnel, so that stretch
    // has no bed (`mihata_specimen`).
    //
    // Neurovascular round 3 (R31a section 2.3, the lead's decision): the
    // posture is Table 3's, "maximum forearm supination, and maximum wrist
    // extension" (the Discussion's words), the model's range ends. Round 4
    // asserted the wrist neutral with the forearm at the reference pose's
    // −78°; that run is printed beside it. The band is unchanged.
    //
    // Printed with it (R31a section 2.4), none asserted:
    // - the no-slide bound: the bed's own lengthening between the two
    //   stations over the gauge's slack length, as if the nerve slid not at
    //   all through either station. If it is below the band, no bed rule
    //   can reach Mihata, and the shortfall lies in the path (stations,
    //   wraps), not the bed;
    // - the absolute strains from slack at 0° and 90°, against Table 3's
    //   −4.6 ± 1.5 and +4.7 ± 1.2 % (SEM; SD 4.0 and 3.2): Mihata's l₀ is
    //   each segment's length after harvest, the slack length the model's
    //   rest length stands for;
    // - the gradient: six 1 cm segments ending at the tunnel, against Table
    //   3's 6.4, 5.7, 7.2, 10.8, 11.2, 14.1 % (proximal to distal);
    // - the bead gauge: beads 1 cm apart laid on the nerve at 45° of elbow
    //   flexion with the forearm and wrist neutral (Methods), the last at the
    //   tunnel, then carried by the material through the series.
    let arm = specimen_arm()?;
    let (specimen, struthers, tunnel) = mihata_specimen(&arm)?;
    let file = NerveFile::atlas()?;
    let cut = |at: &str| -> Found<NerveSet> {
        Ok(NerveSet::on(&arm, &file.cut_at("ulnar", at)?)?.in_condition(BedCondition::Cadaver))
    };
    let segment = |states: &[NerveState]| {
        segment_strain(states, "ulnar", "arcade of Struthers", MIHATA_TUNNEL)
    };
    let shoulder = MIHATA_SHOULDER;
    // The asserted run: Table 3's posture, the bed opened.
    let table3 = [
        &[][..],
        &[
            shoulder,
            FULL_SUPINATION,
            FULL_EXTENSION,
            ("elbow_flexion", 0.0),
        ][..],
        &[
            shoulder,
            FULL_SUPINATION,
            FULL_EXTENSION,
            ("elbow_flexion", 90.0),
        ][..],
    ];
    let series = follow(&specimen, &arm, &table3)?;
    let change = segment(&series[1..])?;
    // Round 4's assertion: the forearm at the reference pose, wrist neutral.
    let neutral = [
        &[][..],
        &[shoulder, ("elbow_flexion", 0.0)][..],
        &[shoulder, ("elbow_flexion", 90.0)][..],
    ];
    let round4 = segment(&follow(&specimen, &arm, &neutral)?[1..])?;
    // Round 3's: the bed intact.
    let intact_states = follow(&cut(MIHATA_CUT)?, &arm, &neutral)?;
    let intact = segment(&intact_states[1..])?;
    let tension = |s: &NerveState| s.line("ulnar").and_then(|l| l.tension).unwrap_or(0.0);
    // Round 2's runs: root tied, shoulder at rest and at 60°.
    let tied = NerveSet::atlas(&arm)?.in_condition(BedCondition::Cadaver);
    let at_rest = follow(
        &tied,
        &arm,
        &[&[("elbow_flexion", 0.0)], &[("elbow_flexion", 90.0)]],
    )?;
    let tied_60 = follow(&tied, &arm, &neutral[1..])?;
    // Where the cut lies matters little: cut instead at the upper arm.
    let upper = follow(
        &cut("medial to the brachial artery, upper arm")?,
        &arm,
        &neutral,
    )?;
    println!(
        "ulnar strain, Struthers → cubital tunnel, elbow 0° → 90°, cadaver, root cut at the \
         {MIHATA_CUT}, shoulder 60°, bed opened from 30 mm above Struthers to the tunnel, forearm \
         fully supinated (−85°) and wrist fully extended (−79°), Table 3's posture (asserted): \
         {change:+.2} % (mihata2025: +9.3 ± 2.6 SD, band 6.7 to 11.9). Beside it: round 4's \
         assertion, forearm at the reference −78° and wrist neutral {round4:+.2} %; bed intact \
         {intact:+.2} % (tension at the start {:.3} N); cut at the upper arm, bed intact {:+.2} %. \
         Round 2, root tied, bed intact: shoulder at rest {:+.2} % ({:.3} N at the start), \
         shoulder 60° {:+.2} % ({:.2} N)",
        tension(&intact_states[1]),
        segment(&upper[1..])?,
        segment(&at_rest)?,
        tension(&at_rest[0]),
        segment(&tied_60)?,
        tension(&tied_60[0]),
    );
    // The no-slide bound, in Table 3's run.
    let in_situ = 1.0 + specimen.law().in_situ_strain;
    let slack = (tunnel - struthers) / in_situ;
    let bed_length = |s: &NerveState| -> Found<f64> {
        let line = s.line("ulnar").ok_or("no ulnar")?;
        let arc = |name: &str| -> Found<f64> { Ok(line.station(name).ok_or("no station")?.arc) };
        Ok(arc(MIHATA_TUNNEL)? - arc("arcade of Struthers")?)
    };
    let (bed0, bed90) = (bed_length(&series[1])?, bed_length(&series[2])?);
    println!(
        "  no-slide bound: the bed between Struthers and the tunnel {:.2} → {:.2} mm over a slack \
         length of {:.2} mm: {:+.2} → {:+.2} % from slack, a change of {:+.2} % (the band starts \
         at 6.7)",
        1e3 * bed0,
        1e3 * bed90,
        1e3 * slack,
        100.0 * (bed0 / slack - 1.0),
        100.0 * (bed90 / slack - 1.0),
        100.0 * (bed90 - bed0) / slack
    );
    println!(
        "  absolute strain from slack: {:+.2} % at 0° (mihata2025: −4.6 ± 4.0 SD), {:+.2} % at \
         90° (+4.7 ± 3.2 SD); the model's in situ strain in the reference pose is {:+.1} %",
        mihata_strain(&series[1])?,
        mihata_strain(&series[2])?,
        100.0 * specimen.law().in_situ_strain
    );
    let change_between = |a: f64, b: f64| -> Found<f64> {
        Ok(ulnar_strain_between(&series[2], a, b)? - ulnar_strain_between(&series[1], a, b)?)
    };
    let gradient = (0..6)
        .map(|k| {
            let a = tunnel - 0.060 + 0.010 * f64::from(k);
            change_between(a, a + 0.010)
        })
        .collect::<Found<Vec<f64>>>()?;
    println!(
        "  gradient, six 1 cm segments of the reference pose ending at the tunnel, proximal to \
         distal: {} % (mihata2025: +6.4, +5.7, +7.2, +10.8, +11.2, +14.1 %)",
        listed(&gradient, 2)
    );
    // The bead gauge: laid at 45°, forearm and wrist neutral, bed opened.
    let laid = follow(
        &specimen,
        &arm,
        &[
            &[],
            &[
                shoulder,
                ("forearm_pronation", 0.0),
                ("wrist_flexion", 0.0),
                ("elbow_flexion", 45.0),
            ],
        ],
    )?;
    let at45 = laid[1].line("ulnar").ok_or("no ulnar")?;
    let tunnel45 = at45.station(MIHATA_TUNNEL).ok_or("no tunnel")?.arc;
    let beads = (0..=6)
        .map(|k| material_at(at45, tunnel45 - 0.060 + 0.010 * f64::from(k)))
        .collect::<Found<Vec<f64>>>()?;
    let bead_segments = beads
        .windows(2)
        .map(|w| change_between(w[0], w[1]))
        .collect::<Found<Vec<f64>>>()?;
    println!(
        "  bead gauge laid at 45° (forearm and wrist neutral), 60 mm ending at the tunnel, over \
         {:.2} mm of the reference pose's material: {:+.2} % (mihata2025: +9.3 ± 2.6 SD); its six \
         segments {} %; from slack {:+.2} → {:+.2} %",
        1e3 * (beads[6] - beads[0]),
        change_between(beads[0], beads[6])?,
        listed(&bead_segments, 2),
        ulnar_strain_between(&series[1], beads[0], beads[6])?,
        ulnar_strain_between(&series[2], beads[0], beads[6])?
    );
    // Neurovascular round 4 (R42a 6.1 item 1): the turn's radius is
    // unmeasured (R42a 1.2: no source gives the groove's radius or the
    // nerve's distance behind the flexion axis). It stays derived, the tunnel
    // point's offset from the axis (9.74 mm); printed beside it, two radii
    // read off the model's humerus: its posterior surface at the axis level
    // behind the nerve plus the nerve's radius (7.8 + 1.37 = 9.2 mm), and the
    // least that clears the bone 5 mm above the axis by the nerve's radius
    // (12.6 mm).
    let mut sensitivity = Vec::new();
    for radius in [0.0092, 0.0126] {
        let mut file = NerveFile::atlas()?.cut_at("ulnar", MIHATA_CUT)?;
        for line in file.lines.iter_mut().filter(|l| l.name == "ulnar") {
            for wrap in &mut line.wraps {
                wrap.radius = radius;
            }
        }
        let set = NerveSet::on(&arm, &file)?.in_condition(BedCondition::Cadaver);
        let (a, b) = (
            set.station_arc("ulnar", "arcade of Struthers")
                .ok_or("no Struthers")?,
            set.station_arc("ulnar", MIHATA_TUNNEL).ok_or("no tunnel")?,
        );
        let opened = set.opened("ulnar", a - 0.03, b)?;
        let s = follow(&opened, &arm, &table3)?;
        sensitivity.push(format!(
            "{:.1} mm {:+.2} % (no-slide bound {:+.2} %)",
            1e3 * radius,
            segment(&s[1..])?,
            100.0 * (bed_length(&s[2])? - bed_length(&s[1])?) / ((b - a) / in_situ)
        ));
    }
    println!(
        "  the turn's radius (unmeasured; 9.74 mm derived, asserted): {}",
        sensitivity.join("; ")
    );
    // Neurovascular round 4, staged waviness (judged; R42a 6.1 item 2: no
    // source sizes it per millimetre). Each of the six 1 cm segments ending
    // at the tunnel is given the waviness that would make its chord strain
    // in extension Mihata's (Table 3: −5.5, −2.2, −3.8, −1.9, −3.6, −9.2 %),
    // the model's own strain there kept: the whole difference read as
    // waviness. Printed only: the gauge change and the six segments' chord
    // strains against their wavy slack lengths.
    let from_slack0 = mihata_strain(&series[1])? / 100.0;
    let extension = [-5.5, -2.2, -3.8, -1.9, -3.6, -9.2];
    let mut wavy = specimen.clone();
    let segment_at = |k: usize| tunnel - 0.060 + 0.010 * k as f64;
    for (k, e) in extension.iter().enumerate() {
        let extra = (1.0 + from_slack0) / (1.0 + e / 100.0) - 1.0;
        wavy = wavy.with_waviness("ulnar", segment_at(k), segment_at(k + 1), extra)?;
    }
    let ws = follow(&wavy, &arm, &table3)?;
    let chord = |state: &NerveState, a: f64, b: f64| -> Found<f64> {
        let slack = wavy.slack_between("ulnar", a, b).ok_or("no slack")?;
        Ok(100.0 * ((1.0 + ulnar_strain_between(state, a, b)? / 100.0) / slack - 1.0))
    };
    let wavy_segments = (0..6)
        .map(|k| {
            Ok(chord(&ws[2], segment_at(k), segment_at(k + 1))?
                - chord(&ws[1], segment_at(k), segment_at(k + 1))?)
        })
        .collect::<Found<Vec<f64>>>()?;
    println!(
        "  staged waviness (judged, sized from Table 3's extension strains): the gauge {:+.2} % \
         (from slack {:+.2} → {:+.2} %), its six segments {} % (mihata2025: +6.4, +5.7, +7.2, \
         +10.8, +11.2, +14.1)",
        chord(&ws[2], segment_at(0), segment_at(6))? - chord(&ws[1], segment_at(0), segment_at(6))?,
        chord(&ws[1], segment_at(0), segment_at(6))?,
        chord(&ws[2], segment_at(0), segment_at(6))?,
        listed(&wavy_segments, 2)
    );
    assert!((change - 9.3).abs() <= 2.6, "{change:.2} %");
    Ok(())
}

/// Each of `mihata2025`'s six bead segments' midpoints, laid at 45° with the
/// forearm and wrist neutral (the Methods; as the bead gauge of
/// `ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion`): the
/// reference arcs of the material under them.
fn mihata_beads(specimen: &NerveSet, arm: &Arm) -> Found<Vec<f64>> {
    let laid = follow(
        specimen,
        arm,
        &[
            &[],
            &[
                MIHATA_SHOULDER,
                ("forearm_pronation", 0.0),
                ("wrist_flexion", 0.0),
                ("elbow_flexion", 45.0),
            ],
        ],
    )?;
    let at45 = laid[1].line("ulnar").ok_or("no ulnar")?;
    let tunnel45 = at45.station(MIHATA_TUNNEL).ok_or("no tunnel")?.arc;
    (0..=6)
        .map(|k| material_at(at45, tunnel45 - 0.060 + 0.010 * f64::from(k)))
        .collect()
}

/// Where the material that lay at reference arc `at` now lies along the
/// line's course (m from its start): its bed point's arc plus its
/// excursion. On the humerus's spans the course is carried by the humerus,
/// so its change with the humerus still is the slide against the humerus.
fn course_position(line: &LineState, at: f64) -> Found<f64> {
    for pair in line.profile.windows(2) {
        let (a, b) = (pair[0].reference_arc, pair[1].reference_arc);
        if b > a && (a..=b).contains(&at) {
            let t = (at - a) / (b - a);
            let place = |p: &BedPoint| p.arc + p.excursion;
            return Ok(place(&pair[0]) + t * (place(&pair[1]) - place(&pair[0])));
        }
    }
    Err("off the line".into())
}

/// Each bead segment's midpoint's glide (mm, towards the tunnel positive)
/// from state `a` to state `b`.
fn mihata_glides(beads: &[f64], a: &NerveState, b: &NerveState) -> Found<Vec<f64>> {
    let (la, lb) = (
        a.line("ulnar").ok_or("no ulnar")?,
        b.line("ulnar").ok_or("no ulnar")?,
    );
    beads
        .windows(2)
        .map(|w| {
            let mid = 0.5 * (w[0] + w[1]);
            Ok(1e3 * (course_position(lb, mid)? - course_position(la, mid)?))
        })
        .collect()
}

#[test]
fn ulnar_gliding_by_segment_with_wrist_motion_in_mihata_s_specimens() -> TestResult {
    // mihata2025 (full, Table 1; R42a 2.1 and 6.2 T2): the same 7
    // fresh-frozen specimens, rig and bead gauge as Table 3. Each segment's
    // gliding with the wrist from full flexion to full extension, "the
    // distance from each segment's midpoint, along the segment's line, to
    // the plane through the epicondyle's reference screw", the segment's own
    // length change taken out: its midpoint's slide against the humerus,
    // towards the tunnel positive. Mean ± SEM, n 7; SD = SEM × √7 (derived).
    //
    // Like for like: Mihata's specimen as Table 3's (cut at the cord,
    // shoulder 60°, the exposed stretch opened, cadaver bed), the beads laid
    // at 45° with the forearm and wrist neutral, the wrist between the
    // model's range ends (+87° → −79°). The midpoint's slide is read along the
    // model's course, which the humerus carries over the gauge.
    //
    // Asserted: elbow 90°, forearm supinated, segments 1 (proximal) to 6
    // (at the tunnel) 1.9 ± 0.4, 2.0 ± 0.4, 2.6 ± 0.3, 2.3 ± 0.5, 3.8 ± 0.6
    // and 5.4 ± 1.1 mm (SEM), each within its SD. It is the segment-by-
    // segment test of the wrist series that Table 4 asserts as a strain
    // (`ulnar_strain_with_wrist_extension_at_90_degrees_in_mihata_s_specimens`).
    // Printed: the elbow extended, supinated (1.4, 0.7, 0.4, 0.9, 0.8, 1.1
    // mm), and the elbow at 90°, pronated (1.4, 1.7, 1.8, 1.9, 2.9, 4.0 mm).
    let arm = specimen_arm()?;
    let (specimen, _, _) = mihata_specimen(&arm)?;
    let beads = mihata_beads(&specimen, &arm)?;
    let series = |elbow: f64, forearm: (&'static str, f64)| -> Found<Vec<f64>> {
        let at = |wrist: (&'static str, f64)| {
            [MIHATA_SHOULDER, forearm, ("elbow_flexion", elbow), wrist]
        };
        let (flexed, extended) = (at(FULL_FLEXION), at(FULL_EXTENSION));
        let s = follow(&specimen, &arm, &[&[], &flexed, &extended])?;
        mihata_glides(&beads, &s[1], &s[2])
    };
    let sd = 7.0_f64.sqrt();
    let measured = [
        (1.9, 0.4),
        (2.0, 0.4),
        (2.6, 0.3),
        (2.3, 0.5),
        (3.8, 0.6),
        (5.4, 1.1),
    ];
    let at90 = series(90.0, FULL_SUPINATION)?;
    let extended = series(0.0, FULL_SUPINATION)?;
    let pronated = series(90.0, FULL_PRONATION)?;
    println!(
        "ulnar gliding by segment, wrist full flexion → full extension, Mihata's specimen, \
         segments 1 (proximal) → 6 (at the tunnel), mm towards the tunnel:\n  elbow 90°, \
         supinated (asserted): {} (mihata2025 Table 1: +1.9, +2.0, +2.6, +2.3, +3.8, +5.4; SD \
         1.1, 1.1, 0.8, 1.3, 1.6, 2.9)\n  elbow extended, supinated: {} (+1.4, +0.7, +0.4, +0.9, \
         +0.8, +1.1)\n  elbow 90°, pronated: {} (+1.4, +1.7, +1.8, +1.9, +2.9, +4.0)",
        listed(&at90, 2),
        listed(&extended, 2),
        listed(&pronated, 2)
    );
    let outside: Vec<String> = at90
        .iter()
        .zip(&measured)
        .enumerate()
        .filter(|(_, (model, (mean, sem)))| (*model - mean).abs() > sem * sd)
        .map(|(k, (model, (mean, sem)))| {
            format!(
                "segment {}: {model:+.2} against {mean} ± {:.1}",
                k + 1,
                sem * sd
            )
        })
        .collect();
    assert!(outside.is_empty(), "{}", outside.join("; "));
    Ok(())
}

#[test]
fn ulnar_gliding_by_segment_with_forearm_rotation_in_mihata_s_specimens() -> TestResult {
    // mihata2025 (full, Table 2; R42a 6.2 T3): the same specimens, the wrist
    // neutral, the forearm from full supination to full pronation at 90°:
    // segments 1 → 6 glide 0.3 ± 0.1, 0.3 ± 0.1, 0.4 ± 0.1, 0.4 ± 0.1,
    // 0.3 ± 0.1 and 0.6 ± 0.2 mm (SEM) towards the tunnel. Printed first
    // (R42a: print, then assert), as T2's companion.
    let arm = specimen_arm()?;
    let (specimen, _, _) = mihata_specimen(&arm)?;
    let beads = mihata_beads(&specimen, &arm)?;
    let at = |forearm: (&'static str, f64)| {
        [
            MIHATA_SHOULDER,
            ("wrist_flexion", 0.0),
            ("elbow_flexion", 90.0),
            forearm,
        ]
    };
    let (supinated, pronated) = (at(FULL_SUPINATION), at(FULL_PRONATION));
    let s = follow(&specimen, &arm, &[&[], &supinated, &pronated])?;
    println!(
        "ulnar gliding by segment, forearm full supination → full pronation, elbow 90°, wrist \
         neutral, Mihata's specimen, segments 1 → 6: {} mm (mihata2025 Table 2: +0.3, +0.3, \
         +0.4, +0.4, +0.3, +0.6)",
        listed(&mihata_glides(&beads, &s[1], &s[2])?, 2)
    );
    Ok(())
}

#[test]
fn the_epicondyle_olecranon_span_through_flexion() -> TestResult {
    // R42a 6.2 T8, printed: the cubital tunnel's roof, the retinaculum from
    // the medial epicondyle to the olecranon, is the tunnel station's roof in
    // `nerves.json` (neurovascular round 4), its edge the chord between the
    // atlas's medial-epicondyle and olecranon-tip landmarks. munro2024 (full,
    // CC BY; 60 elbows of 30 embalmed donors, 17 M 13 F, the elbow angle not
    // controlled): roof length 32.1 ± 4.8 mm; men 34.1 ± 4.1, women
    // 29.6 ± 4.6, so 31.85 mm with the sexes weighted equally (the owner's
    // rule, derived). schuind1995 (abstract): the retinaculum lengthens 45 %
    // from full extension to full flexion; james2011 (abstract, 11
    // fresh-frozen): it begins to stretch at 60°. The tip-to-tip chord is not
    // the retinaculum's attachment line, so its change is a bone check, not
    // the band's strain.
    let arm = arm()?;
    let me = landmark("humerus", "medial_epicondyle")?;
    let olecranon = landmark("ulna", "olecranon_tip")?;
    let span = biomech_arm::path_on(
        "roof",
        &[
            biomech_arm::definition::PointDefinition {
                body: "humerus".into(),
                at: me.into(),
            },
            biomech_arm::definition::PointDefinition {
                body: "ulna".into(),
                at: olecranon.into(),
            },
        ],
        &[],
        &arm.bodies,
    )?;
    let lengths = [0.0, 30.0, 60.0, 90.0, 120.0, 145.0]
        .iter()
        .map(|&deg| -> Found<f64> {
            let q = pose(&arm, &[("elbow_flexion", deg)])?;
            Ok(1e3 * span.state(arm.model.skeleton(), &q)?.length)
        })
        .collect::<Found<Vec<f64>>>()?;
    println!(
        "the medial epicondyle to the olecranon tip at 0, 30, 60, 90, 120 and 145° of flexion: {} \
         mm, {:+.0} % from extension to 145° (munro2024: 32.1 ± 4.8 mm, 31.85 with the sexes \
         weighted equally, embalmed, angle not controlled; schuind1995: +45 % to full flexion; \
         james2011: stretches from 60°)",
        listed(&lengths, 1),
        100.0 * (lengths[5] / lengths[0] - 1.0)
    );
    Ok(())
}

#[test]
fn ulnar_strain_with_wrist_extension_at_90_degrees_in_mihata_s_specimens() -> TestResult {
    // mihata2025 (full, Table 4; the same 7 fresh-frozen specimens, rig and
    // gauge as Table 3): elbow at 90°, forearm supinated, the wrist from full
    // flexion to full extension: the Struthers–tunnel strain from +1.9 to
    // +4.7 %, a change of +2.8 ± 0.7 % (SEM; SD 1.9). Like for like (R31a
    // section 2.4, the lead's decision): Mihata's specimen (cut at the cord,
    // shoulder 60°, the bed opened over the exposed stretch, cadaver bed)
    // with the model's range ends for full flexion and extension. It
    // replaces the print of rounds 1–4 (wrist ±60°, root tied, shoulder at
    // rest, bed intact: +0.09 %), which compared unlike conditions.
    let arm = specimen_arm()?;
    let (specimen, _, _) = mihata_specimen(&arm)?;
    let at = |wrist: (&'static str, f64)| {
        [
            MIHATA_SHOULDER,
            FULL_SUPINATION,
            ("elbow_flexion", 90.0),
            wrist,
        ]
    };
    let (flexed, extended) = (at(FULL_FLEXION), at(FULL_EXTENSION));
    let states = follow(&specimen, &arm, &[&[], &flexed, &extended])?;
    let change = mihata_strain(&states[2])? - mihata_strain(&states[1])?;
    println!(
        "ulnar strain, Struthers → cubital tunnel, wrist full flexion (+87°) → full extension \
         (−79°), elbow 90°, forearm supinated (−85°), Mihata's specimen (asserted): {change:+.2} % \
         (mihata2025 Table 4: +2.8 ± 1.9 SD); from slack {:+.2} → {:+.2} % (+1.9 → +4.7)",
        mihata_strain(&states[1])?,
        mihata_strain(&states[2])?
    );
    assert!((change - 2.8).abs() <= 1.9, "{change:.2} %");
    Ok(())
}

#[test]
fn ulnar_strain_with_forearm_pronation_at_90_degrees_in_mihata_s_specimens() -> TestResult {
    // mihata2025 (full, Table 5; the same 7 specimens): elbow at 90°, wrist
    // extended, the forearm from supination to pronation: a change of
    // −0.1 ± 0.2 % (SEM; SD 0.5). Like for like as Table 4, with the model's
    // range ends for full supination and pronation. Not run before this
    // round.
    let arm = specimen_arm()?;
    let (specimen, _, _) = mihata_specimen(&arm)?;
    let at = |forearm: (&'static str, f64)| {
        [
            MIHATA_SHOULDER,
            FULL_EXTENSION,
            ("elbow_flexion", 90.0),
            forearm,
        ]
    };
    let (supinated, pronated) = (at(FULL_SUPINATION), at(FULL_PRONATION));
    let states = follow(&specimen, &arm, &[&[], &supinated, &pronated])?;
    let change = mihata_strain(&states[2])? - mihata_strain(&states[1])?;
    println!(
        "ulnar strain, Struthers → cubital tunnel, forearm full supination (−85°) → full \
         pronation (+76.9°), elbow 90°, wrist extended (−79°), Mihata's specimen (asserted): \
         {change:+.2} % (mihata2025 Table 5: −0.1 ± 0.5 SD); from slack {:+.2} → {:+.2} %",
        mihata_strain(&states[1])?,
        mihata_strain(&states[2])?
    );
    assert!((change + 0.1).abs() <= 0.5, "{change:.2} %");
    Ok(())
}

#[test]
fn ulnar_excursion_above_the_epicondyle_with_elbow_flexion() -> TestResult {
    // novak2012 (abstract): 11 fresh arms, extension to full flexion: the
    // nerve slid 7 ± 3 mm 3 cm proximal to the medial epicondyle and 2 ± 2 mm
    // 14 cm proximal (about 0 at the epicondyle itself, no spread given).
    // Cadaver bed (R23a 3.4).
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?.in_condition(BedCondition::Cadaver);
    let states = follow(
        &nerves,
        &arm,
        &[&[("elbow_flexion", 0.0)], &[("elbow_flexion", 140.0)]],
    )?;
    let tunnel_station = "cubital tunnel (Osborne's band)";
    let at = |s: &NerveState, back: f64| nerves.excursion_beyond(s, "ulnar", tunnel_station, -back);
    let three = (at(&states[1], 0.03)? - at(&states[0], 0.03)?) * 1e3;
    let fourteen = (at(&states[1], 0.14)? - at(&states[0], 0.14)?) * 1e3;
    let tunnel = slide(&states, "ulnar", tunnel_station)?;
    let ulnar = states[1].line("ulnar").ok_or("no ulnar")?;
    let tension = ulnar.tension.ok_or("no ulnar tension")?;
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let moment = ulnar.moments.as_ref().ok_or("no moments")?[elbow].abs();
    let share = moment / gravity_moment(&arm)?;
    // Neurovascular round 4: the tunnel's station is its roof's edge, which
    // moves distally along the course with flexion; the places above it are
    // reference arcs on the humerus's spans, fixed against bone as before.
    let entry = slide(&states, "ulnar", "retrocondylar groove, proximal end")?;
    println!(
        "ulnar, elbow 0° → 140°, cadaver: past the tunnel's roof {tunnel:.2} mm (novak2012: about \
         0 against the epicondyle; R23a 1-D, a ring on the humerus: 10.05), at the groove's entry \
         {entry:.2} mm, 3 cm above the tunnel {three:.2} mm (7 ± 3; R23a 1-D: 7.22), 14 cm above \
         {fourteen:.2} mm (2 ± 2; R23a 1-D: 1.19); largest tension at 140° {tension:.2} N (R23a \
         1-D: 2.45), its moment about the elbow {:.2} % of the gravity moment (R23a: 1.04)",
        100.0 * share
    );
    assert!((three.abs() - 7.0).abs() <= 3.0, "3 cm: {three:.2} mm");
    assert!(
        (fourteen.abs() - 2.0).abs() <= 2.0,
        "14 cm: {fourteen:.2} mm"
    );
    assert!(share < 0.03, "{:.2} %", 100.0 * share);
    Ok(())
}

#[test]
fn reported_comparisons_without_a_spread() -> TestResult {
    // Targets whose read gives no spread, or that are cadaver abstracts:
    // printed beside the model, for the report, not asserted. Cadaver
    // studies in the cadaver bed, living ones in the living bed.
    let arm = arm()?;
    let cadaver = NerveSet::atlas(&arm)?.in_condition(BedCondition::Cadaver);
    let living = NerveSet::atlas(&arm)?;
    let elbow = |nerves: &NerveSet, line: &str, station: &str, from: f64, to: f64| {
        let s = follow(
            nerves,
            &arm,
            &[&[("elbow_flexion", from)], &[("elbow_flexion", to)]],
        )?;
        slide(&s, line, station)
    };
    let wrist = |nerves: &NerveSet, line: &str, station: &str| {
        let s = follow(
            nerves,
            &arm,
            &[&[("wrist_flexion", -60.0)], &[("wrist_flexion", 65.0)]],
        )?;
        slide(&s, line, station)
    };
    let tunnel = "cubital tunnel (Osborne's band)";
    // nagashima2022 (full, 6 fresh-frozen, 77 y): +13.2 % at a 15 mm gauge
    // centred 2 cm above the medial epicondyle, elbow 0° → 125° in ULNT3
    // (shoulder abducted, wrist extended); no spread printed.
    let ulnt3 = [("shoulder_abduction", 90.0), ("wrist_flexion", -60.0)];
    let s = follow(
        &cadaver,
        &arm,
        &[
            &[ulnt3[0], ulnt3[1], ("elbow_flexion", 0.0)],
            &[ulnt3[0], ulnt3[1], ("elbow_flexion", 125.0)],
        ],
    )?;
    let centre = reference_arc(&s[0], "ulnar", tunnel)? - 0.020;
    let gauge = |state: &NerveState| -> Found<f64> {
        Ok(state
            .line("ulnar")
            .ok_or("no ulnar")?
            .strain_between(centre - 0.0075, centre + 0.0075)
            .ok_or("off the line")?)
    };
    println!(
        "ulnar strain, 15 mm gauge 2 cm above the epicondyle, elbow 0° → 125° (shoulder 90°, \
         wrist 60° extended), cadaver: {:+.2} % (nagashima2022: +13.2; R23a 1-D, shoulder and \
         wrist at rest: +9.24)",
        100.0 * (gauge(&s[1])? - gauge(&s[0])?)
    );
    // nagashima2021 (abstract, 4 fresh-frozen limbs): the largest excursion,
    // 10.5 mm, 2 cm above the medial epicondyle, elbow 0° → 120°.
    let s = follow(
        &cadaver,
        &arm,
        &[&[("elbow_flexion", 0.0)], &[("elbow_flexion", 120.0)]],
    )?;
    let at = |state: &NerveState| cadaver.excursion_beyond(state, "ulnar", tunnel, -0.02);
    println!(
        "ulnar 2 cm above the epicondyle, elbow 0° → 120°, cadaver: {:.2} mm (nagashima2021: \
         10.5; R23a 1-D: 6.58)",
        (at(&s[1])? - at(&s[0])?) * 1e3
    );
    // mihata2025's wrist series (Table 4) is now its own like-for-like test
    // (`ulnar_strain_with_wrist_extension_at_90_degrees_in_mihata_s_specimens`).
    // wright1996, wright2001, wright2005 (abstracts, 10 cadaver arms each).
    // wright1996's 12.3 mm at the elbow conflicts with a held line in a
    // bed (R23a 3.4): in flexion the median's bed in front of the elbow
    // shortens, and a tension-only line held there goes slack locally
    // instead of sliding. Wright dissected the nerve to mark it; how much of
    // its bed survived is not in the abstract (Access needed: the full text).
    // So it is printed as a reference, not asserted.
    println!(
        "median at the elbow, full elbow motion 0° → 140°, cadaver: {:.2} mm (wright1996: 12.3 in \
         flexion; R23a 1-D: -1.87; conflict: the bed shortens in flexion and the held line goes \
         slack rather than sliding, and Wright freed the nerve to mark it); frictionless {:.2}",
        elbow(
            &cadaver,
            "median",
            "medial to biceps, above the elbow",
            0.0,
            140.0
        )?,
        elbow(
            &NerveSet::atlas(&arm)?.with_bed(Bed::FRICTIONLESS),
            "median",
            "medial to biceps, above the elbow",
            0.0,
            140.0
        )?
    );
    // The Wright series marked the nerves in dissected arms, so their beds
    // were opened; each is printed in the cadaver bed and frictionless
    // (round 1). Round 3 split the cadaver condition: intact specimens
    // (mihata2025, novak2012) keep the cadaver bed, and a dissected
    // specimen's opened stretch has no bed (`NerveSet::opened`). How much of
    // each Wright specimen was opened is not in the abstracts, and the full
    // texts are not to hand (none in local/ or the registry, 2026-11-28),
    // so these stay printed references: frictionless is the bound for a
    // nerve opened along its whole length.
    let free = NerveSet::atlas(&arm)?.with_bed(Bed::FRICTIONLESS);
    println!(
        "median at the wrist, 60° extension → 65° flexion, cadaver: {:.2} mm against the radius, \
         {:.2} mm in the carpal tunnel; frictionless {:.2} and {:.2} (wright1996: 19.6)",
        wrist(&cadaver, "median", "palmar cutaneous branch origin")?,
        wrist(&cadaver, "median", "carpal tunnel, proximal")?,
        wrist(&free, "median", "palmar cutaneous branch origin")?,
        wrist(&free, "median", "carpal tunnel, proximal")?
    );
    // Neurovascular round 4: the tunnel's station is its roof's edge, which
    // moves along the course with flexion, so the slide against bone at the
    // elbow is read where the nerve enters its groove (a ring on the
    // humerus); the slide past the roof's edge is printed beside it.
    let entry = "retrocondylar groove, proximal end";
    println!(
        "ulnar at the elbow, 10° → 90°, cadaver: {:.2} mm against the humerus at the groove's \
         entry, {:.2} mm past the tunnel's roof; frictionless {:.2} and {:.2} (wright2001: 5.1 \
         against bone; R23a 1-D: 5.58)",
        elbow(&cadaver, "ulnar", entry, 10.0, 90.0)?,
        elbow(&cadaver, "ulnar", tunnel, 10.0, 90.0)?,
        elbow(&free, "ulnar", entry, 10.0, 90.0)?,
        elbow(&free, "ulnar", tunnel, 10.0, 90.0)?
    );
    // R42a 6.2 T7 (abstracts; postures and ranges differ, printed only): the
    // nerve's movement at the proximal tunnel to maximum flexion, against
    // bone: aoki2005 12.4 ± 2.4 mm (45° → maximum, 7 fresh-frozen), mahan2015
    // 11.6 ± 1.8 mm (7 fresh arms, with wrist extension), grewal2000 14 mm.
    println!(
        "ulnar at the groove's entry, 0° → 140°, cadaver: {:.2} mm; 45° → 140° {:.2} mm \
         (aoki2005: 12.4 ± 2.4, 45° → maximum; mahan2015: 11.6 ± 1.8; grewal2000: 14)",
        elbow(&cadaver, "ulnar", entry, 0.0, 140.0)?,
        elbow(&cadaver, "ulnar", entry, 45.0, 140.0)?
    );
    println!(
        "ulnar at the wrist, 60° extension → 65° flexion, cadaver: {:.2} mm against the ulna, \
         {:.2} mm in Guyon's canal; frictionless {:.2} and {:.2} (wright2001: 13.6)",
        wrist(&cadaver, "ulnar", "distal forearm, with the ulnar artery")?,
        wrist(&cadaver, "ulnar", "Guyon's canal, proximal")?,
        wrist(&free, "ulnar", "distal forearm, with the ulnar artery")?,
        wrist(&free, "ulnar", "Guyon's canal, proximal")?
    );
    println!(
        "radial at the elbow, 10° → 90°, cadaver: {:.2} mm through the lateral septum, {:.2} mm \
         at the Frohse arcade; frictionless {:.2} and {:.2} (wright2005: 8.8)",
        elbow(&cadaver, "radial", "through the lateral septum", 10.0, 90.0)?,
        elbow(
            &cadaver,
            "posterior_interosseous",
            "arcade of Frohse",
            10.0,
            90.0
        )?,
        elbow(&free, "radial", "through the lateral septum", 10.0, 90.0)?,
        elbow(
            &free,
            "posterior_interosseous",
            "arcade of Frohse",
            10.0,
            90.0
        )?
    );
    // suwannaphisit2021 (full, CC BY; 20 limbs of 10 fresh-frozen cadavers,
    // 8 M 2 F, 74.1 ± 5.7 y; R31a section 1.2): the lateral epicondyle to the
    // radial nerve at the lateral septum by digital caliper, elbow 0, 30, 60,
    // 90 and 120°, after a triceps split (the nerve's posterior bed opened
    // over the groove), prone and in lateral decubitus. Read as the nerve's
    // position against the humerus: its distance from the epicondyle grows
    // with a proximal slide, so it is compared with minus the model's
    // excursion at the septum (distal positive). Like for like as far as the
    // paper goes: whole cadavers (the root is kept: tied), the cadaver bed
    // opened from the spiral groove to the septum, the shoulder at rest (the
    // two positions' shoulder angles are not given). Printed only: unpaired
    // means, a caliper, and spreads labelled SD that behave like SEMs.
    let groove = cadaver
        .station_arc("radial", "spiral groove")
        .ok_or("no groove")?;
    let septum = cadaver
        .station_arc("radial", "through the lateral septum")
        .ok_or("no septum")?;
    let split = NerveSet::atlas(&arm)?
        .in_condition(BedCondition::Cadaver)
        .opened("radial", groove, septum)?;
    let angles = [0.0, 30.0, 60.0, 90.0, 120.0];
    let proximal = |nerves: &NerveSet| -> Found<Vec<f64>> {
        let poses: Vec<[(&str, f64); 1]> = angles.iter().map(|&a| [("elbow_flexion", a)]).collect();
        let refs: Vec<Pose> = poses.iter().map(|p| &p[..]).collect();
        let s = follow(nerves, &arm, &refs)?;
        s.iter()
            .map(|state| {
                Ok(-1e3
                    * (excursion(state, "radial", "through the lateral septum")?
                        - excursion(&s[0], "radial", "through the lateral septum")?))
            })
            .collect()
    };
    println!(
        "radial at the lateral septum, proximal slide from 0° at 0, 30, 60, 90, 120° of elbow \
         flexion, cadaver, bed opened from the groove to the septum: {} mm; bed intact {} mm; \
         frictionless {} mm (suwannaphisit2021, distance from the epicondyle less that at 0°: \
         prone +1.21, +2.55, +3.38, −2.08; lateral decubitus +2.94, +3.08, +2.24, +2.71 mm, at \
         30 to 120°)",
        listed(&proximal(&split)?, 2),
        listed(&proximal(&cadaver)?, 2),
        listed(&proximal(&free)?, 2)
    );
    // dilley2007 (abstract, living): the ulnar nerve moved 0.7 ± 0.2 mm in
    // the forearm (n 4) with 90° of elbow flexion, "remarkably little": it
    // straightens instead. The model has no waviness, so it slides (R23a
    // 3.3); printed to keep the disagreement in view. Round 3: no measured
    // undulation of the living ulnar nerve (amplitude, wavelength, or the
    // bed lengthening taken up before it slides) was found; dilley2007's
    // abstract says it measured the upper-arm folding but gives no numbers,
    // so the waviness waits for its full text.
    println!(
        "ulnar in the forearm, elbow 0° → 90°, living: {:.2} mm at the FCU heads (dilley2007: \
         0.7 ± 0.2; the living nerve straightens, the model has no waviness)",
        elbow(
            &living,
            "ulnar",
            "between the heads of flexor carpi ulnaris",
            0.0,
            90.0
        )?
    );
    // kleinrensink1995 (full, 10 embalmed arms): the median's tension change
    // for elbow 90° → extension, 8.44 N at PP (2 cm above the pronator) and
    // 4.81 N at Wr (2 cm above the radial styloid). The model's toe law
    // carries a tenth of the embalmed tension, so only the gradient (the
    // cadaver bed's 18.7 N/m) is taken from it (R23a 3.4).
    let s = follow(
        &cadaver,
        &arm,
        &[&[("elbow_flexion", 90.0)], &[("elbow_flexion", 0.0)]],
    )?;
    let pt = reference_arc(&s[0], "median", "between the heads of pronator teres")?;
    let tension_near = |state: &NerveState, at: f64| -> Found<f64> {
        let line = state.line("median").ok_or("no median")?;
        let area = 8.3e-6;
        Ok(area * stress_at(&cadaver, line, at)?)
    };
    println!(
        "median tension change at PP, elbow 90° → 0°, cadaver: {:+.2} N (kleinrensink1995: 8.44, \
         embalmed; R23a 1-D: 0.28)",
        tension_near(&s[1], pt - 0.02)? - tension_near(&s[0], pt - 0.02)?
    );
    Ok(())
}

/// The stress at reference arc `at` along a line, from the strain of the
/// millimetre of material there.
fn stress_at(nerves: &NerveSet, line: &biomech_arm::nerves::LineState, at: f64) -> Found<f64> {
    let strain = line
        .strain_between(at - 0.0005, at + 0.0005)
        .ok_or("off the line")?;
    Ok(nerves.law().stress(strain))
}

// ------------------------------------------------------------------ R23a and round 1 reproduced

#[test]
fn a_frictionless_bed_is_round_1() -> TestResult {
    // With f = 0 the bed is round 1's frictionless rings, and the model
    // gives round 1's results (reports/nerves-round1.md section 3; a
    // regression window on the model's own values), on round 1's arm, whose
    // shoulder blade did not move.
    let arm = Arm::atlas_as_drawn(Tendon::Rigid)?;
    let nerves = NerveSet::atlas(&arm)?.with_bed(Bed::FRICTIONLESS);
    let s = follow(
        &nerves,
        &arm,
        &[&[("elbow_flexion", 90.0)], &[("elbow_flexion", 0.0)]],
    )?;
    let palm = slide(&s, "median", "palmar cutaneous branch origin")?.abs();
    let upper = slide(
        &s,
        "median",
        "medial bicipital groove, with the brachial artery",
    )?;
    let strain =
        100.0 * (s[1].line("median").ok_or("")?.strain - s[0].line("median").ok_or("")?.strain);
    let shoulder = ("shoulder_abduction", 60.0);
    let m = follow(
        &nerves,
        &arm,
        &[
            &[shoulder, ("elbow_flexion", 0.0)],
            &[shoulder, ("elbow_flexion", 90.0)],
        ],
    )?;
    let ulnar =
        100.0 * (m[1].line("ulnar").ok_or("")?.strain - m[0].line("ulnar").ok_or("")?.strain);
    let segment = segment_strain(
        &m,
        "ulnar",
        "arcade of Struthers",
        "cubital tunnel (Osborne's band)",
    )?;
    println!(
        "frictionless: median palm {palm:.2} mm (round 1: 3.99), upper arm {upper:.2} (5.55), \
         strain {strain:+.2} % (2.21); ulnar {ulnar:+.2} % (2.05), its Struthers-tunnel segment \
         {segment:+.2} % (the same: uniform)"
    );
    assert!((palm - 3.99).abs() < 0.01);
    assert!((upper - 5.55).abs() < 0.01);
    assert!((strain - 2.21).abs() < 0.01);
    // Re-pinned in neurovascular round 4 (the model's own value, not a
    // measurement): the ulnar line now enters its groove at the epicondyle's
    // proximal end before it turns, +2.05 → +2.06 %.
    assert!((ulnar - 2.06).abs() < 0.01);
    assert!((segment - ulnar).abs() < 1e-6);
    Ok(())
}

/// R23a's one-dimensional geometry (`tools/research/r23a/r23a_nerve_bed.py`):
/// a line's station arcs as straight distances between its stations in
/// `nerves.json`, mm.
fn straight_arcs(file: &NerveFile, line: &str) -> Found<(Vec<String>, Vec<f64>)> {
    let line = file
        .lines
        .iter()
        .find(|l| l.name == line)
        .ok_or("no such line")?;
    let mut arcs = vec![0.0];
    for pair in line.stations.windows(2) {
        let d: f64 = (0..3)
            .map(|i| (pair[1].at[i] - pair[0].at[i]).powi(2))
            .sum();
        arcs.push(arcs[arcs.len() - 1] + 1e3 * d.sqrt());
    }
    Ok((line.stations.iter().map(|s| s.name.clone()).collect(), arcs))
}

/// R23a's 1-D line: the bed lengthens on the span ending at each station
/// named in `spans` by `change(q)` mm (q: elbow and wrist angles, rad).
struct OneD {
    names: Vec<String>,
    arcs: Vec<f64>,
    spans: Vec<(usize, f64)>,
}

impl OneD {
    fn new(file: &NerveFile, line: &str, spans: &[(&str, f64)]) -> Found<Self> {
        let (names, arcs) = straight_arcs(file, line)?;
        let spans = spans
            .iter()
            .map(|(name, per_rad)| {
                Ok((
                    names.iter().position(|n| n == name).ok_or("no station")?,
                    *per_rad,
                ))
            })
            .collect::<Found<_>>()?;
        Ok(Self { names, arcs, spans })
    }

    fn arc(&self, name: &str) -> Found<f64> {
        Ok(self.arcs[self
            .names
            .iter()
            .position(|n| n == name)
            .ok_or("no station")?]
            * 1e-3)
    }

    /// Station arcs (m) with the joints turned from the reference by `turn`
    /// (rad, one per span).
    fn at(&self, turn: &[f64]) -> Vec<f64> {
        let mut added = vec![0.0; self.arcs.len()];
        for (&(end, per_rad), &t) in self.spans.iter().zip(turn) {
            for a in added.iter_mut().skip(end) {
                *a += per_rad * t;
            }
        }
        self.arcs
            .iter()
            .zip(added)
            .map(|(a, d)| 1e-3 * (a + d))
            .collect()
    }

    fn line(&self, law: NerveLaw, area_mm2: f64, bed: Bed) -> Found<BedLine> {
        Ok(BedLine::new(
            law,
            area_mm2 * 1e-6,
            bed,
            &self.at(&[0.0; 2][..self.spans.len()]),
        )?)
    }
}

#[test]
fn the_bed_reproduces_r23a_s_one_dimensional_results() -> TestResult {
    // R23a's model (tools/research/r23a/nerve_bed.py) on the Rust solver:
    // the same 1-D geometry (straight distances between the stations of
    // nerves.json, the bed lengthening by radius × turn on the span either
    // side of each held cylinder), the same law, beds and 40 steps per move.
    // A regression window on R23a's printed values (r23a_nerve_bed.py,
    // 60 of 60 match there): within 0.02 of each (mm, %, N); the Rust solver
    // puts a node at every station where R23a's spaces them evenly.
    let arm = arm()?;
    let file = NerveFile::atlas()?;
    let law = NerveLaw::new(&file.law)?;
    let json: serde_json::Value = serde_json::from_str(ATLAS_NERVES_JSON)?;
    let build = |q: &str| -> Found<f64> {
        json["build"]
            .as_array()
            .ok_or("no build")?
            .iter()
            .find(|b| b["quantity"] == q)
            .and_then(|b| b["value"].as_f64())
            .ok_or_else(|| format!("no build value `{q}`").into())
    };
    let radius = |line: &str| -> Found<f64> {
        let l = file
            .lines
            .iter()
            .find(|l| l.name == line)
            .ok_or("no line")?;
        Ok(l.wraps.first().ok_or("no wrap")?.radius * 1e3)
    };
    let reference = arm.reference_pose();
    let ref_elbow = reference[arm.coordinate("elbow_flexion").ok_or("no elbow")?];
    let ref_wrist = reference[arm.coordinate("wrist_flexion").ok_or("no wrist")?];
    let slip = file.bed.slip_to_limit_m;
    let living = Bed::new(file.bed.living.resistance_n_per_m, slip)?;
    let cadaver = Bed::new(file.bed.cadaver.resistance_n_per_m, slip)?;
    let median = OneD::new(
        &file,
        "median",
        &[
            ("between the heads of pronator teres", -radius("median")?),
            (
                "carpal tunnel, distal (division in the palm)",
                -build("median: carpal tunnel moment arm (mm)")?,
            ),
        ],
    )?;
    let ulnar = OneD::new(
        &file,
        "ulnar",
        &[(
            "between the heads of flexor carpi ulnaris",
            radius("ulnar")?,
        )],
    )?;
    let d = std::f64::consts::PI / 180.0;
    let turn_m =
        |elbow: f64, wrist: f64| median.at(&[elbow * d - ref_elbow, wrist * d - ref_wrist]);
    let turn_u = |elbow: f64| ulnar.at(&[elbow * d - ref_elbow]);
    let palm = median.arc("palmar cutaneous branch origin")?;
    let arm_site = median.arc("medial bicipital groove, with the brachial artery")?;
    let fds = median.arc("arch of flexor digitorum superficialis")?;
    let pt = median.arc("between the heads of pronator teres")?;
    let m_elbow = median.arc("medial to biceps, above the elbow")?;
    let struthers = ulnar.arc("arcade of Struthers")?;
    let tunnel = ulnar.arc("cubital tunnel (Osborne's band)")?;
    let ex =
        |l: &BedLine, s: f64| -> Found<f64> { Ok(l.excursion_at(s).ok_or("off the line")? * 1e3) };
    let st = |l: &BedLine, a: f64, b: f64| -> Found<f64> {
        Ok(l.strain_between(a, b).ok_or("off the line")? * 100.0)
    };
    let whole_m = *median.arcs.last().ok_or("empty")? * 1e-3;

    let mut rows: Vec<(&str, f64, f64)> = Vec::new();
    for (bed, tag) in [(Bed::FRICTIONLESS, 0), (living, 1), (cadaver, 2)] {
        // Median, elbow 90 -> 0.
        let mut m = median.line(law, 8.3, bed)?;
        m.move_to(&turn_m(90.0, ref_wrist / d), 40)?;
        let (p0, a0, w0) = (ex(&m, palm)?, ex(&m, arm_site)?, st(&m, 0.0, whole_m)?);
        let t0 = m.tension_at(pt - 0.02).ok_or("off")?;
        m.move_to(&turn_m(0.0, ref_wrist / d), 40)?;
        let (p1, a1, w1) = (ex(&m, palm)?, ex(&m, arm_site)?, st(&m, 0.0, whole_m)?);
        let t1 = m.tension_at(pt - 0.02).ok_or("off")?;
        // Median, wrist 0 -> 40 extension at the reference elbow.
        let mut w = median.line(law, 8.3, bed)?;
        let (f0, q0) = (ex(&w, fds)?, ex(&w, palm)?);
        w.move_to(&turn_m(ref_elbow / d, -40.0), 40)?;
        let wrist = 100.0 * ((ex(&w, palm)? - q0) - (ex(&w, fds)? - f0)) / ((palm - fds) * 1e3);
        // Ulnar, 0 -> 90 (mihata) and 0 -> 140 (novak).
        let mut u = ulnar.line(law, 5.9, bed)?;
        u.move_to(&turn_u(0.0), 40)?;
        let s0 = st(&u, struthers, tunnel)?;
        u.move_to(&turn_u(90.0), 40)?;
        let mihata = st(&u, struthers, tunnel)? - s0;
        let mut n = ulnar.line(law, 5.9, bed)?;
        n.move_to(&turn_u(0.0), 40)?;
        let e0: Vec<f64> = [0.0, 0.03, 0.14]
            .iter()
            .map(|b| ex(&n, tunnel - b))
            .collect::<Found<_>>()?;
        n.move_to(&turn_u(140.0), 40)?;
        let e1: Vec<f64> = [0.0, 0.03, 0.14]
            .iter()
            .map(|b| ex(&n, tunnel - b))
            .collect::<Found<_>>()?;
        match tag {
            0 => {
                rows.push(("frictionless: median palm 90->0 (mm)", -(p1 - p0), 4.00));
                rows.push(("frictionless: median upper arm 90->0 (mm)", a1 - a0, 5.56));
                rows.push(("frictionless: median strain 90->0 (%)", w1 - w0, 2.21));
                rows.push((
                    "frictionless: ulnar Struthers-tunnel 0->90 (%)",
                    mihata,
                    2.07,
                ));
                rows.push((
                    "frictionless: ulnar at the tunnel 0->140 (mm)",
                    e1[0] - e0[0],
                    12.31,
                ));
                rows.push((
                    "frictionless: ulnar 3 cm above 0->140 (mm)",
                    e1[1] - e0[1],
                    11.42,
                ));
                rows.push((
                    "frictionless: ulnar 14 cm above 0->140 (mm)",
                    e1[2] - e0[2],
                    8.14,
                ));
                rows.push((
                    "frictionless: median forearm strain, wrist 40 ext (%)",
                    wrist,
                    1.02,
                ));
            }
            1 => {
                rows.push(("living: median palm 90->0 (mm)", -(p1 - p0), 3.82));
                rows.push(("living: median upper arm 90->0 (mm)", a1 - a0, 5.18));
                rows.push(("living: median strain 90->0 (%)", w1 - w0, 2.21));
                rows.push((
                    "living: median largest tension (N)",
                    m.largest_tension(),
                    0.17,
                ));
                rows.push((
                    "living: median forearm strain, wrist 40 ext (%)",
                    wrist,
                    1.09,
                ));
                rows.push(("living: ulnar Struthers-tunnel 0->90 (%)", mihata, 2.19));
                rows.push(("living: ulnar 3 cm above 0->140 (mm)", e1[1] - e0[1], 11.32));
                rows.push(("living: ulnar 14 cm above 0->140 (mm)", e1[2] - e0[2], 7.98));
            }
            _ => {
                rows.push(("cadaver: ulnar Struthers-tunnel 0->90 (%)", mihata, 7.29));
                rows.push((
                    "cadaver: ulnar at the tunnel 0->140 (mm)",
                    e1[0] - e0[0],
                    10.05,
                ));
                rows.push(("cadaver: ulnar 3 cm above 0->140 (mm)", e1[1] - e0[1], 7.22));
                rows.push((
                    "cadaver: ulnar 14 cm above 0->140 (mm)",
                    e1[2] - e0[2],
                    1.19,
                ));
                rows.push((
                    "cadaver: ulnar largest tension at 140 (N)",
                    n.largest_tension(),
                    2.45,
                ));
                rows.push(("cadaver: median palm 90->0 (mm)", -(p1 - p0), 0.02));
                rows.push((
                    "cadaver: median tension change at PP 90->0 (N)",
                    t1 - t0,
                    0.28,
                ));
                // Median at the elbow station, 0 -> 140.
                let mut e = median.line(law, 8.3, bed)?;
                e.move_to(&turn_m(0.0, ref_wrist / d), 40)?;
                let x0 = ex(&e, m_elbow)?;
                e.move_to(&turn_m(140.0, ref_wrist / d), 40)?;
                rows.push((
                    "cadaver: median at the elbow 0->140 (mm)",
                    ex(&e, m_elbow)? - x0,
                    -1.87,
                ));
            }
        }
    }
    let mut worst: f64 = 0.0;
    for (what, rust, r23a) in &rows {
        println!("{what:55} Rust {rust:8.3}   R23a 1-D {r23a:6.2}");
        worst = worst.max((rust - r23a).abs());
    }
    println!("largest difference {worst:.3}");
    for (what, rust, r23a) in &rows {
        assert!(
            (rust - r23a).abs() <= 0.02,
            "{what}: {rust:.3} against {r23a}"
        );
    }
    Ok(())
}

#[test]
fn the_motion_step_is_fine_enough() -> TestResult {
    // The bed's slip is solved step by step. Steps of a quarter of
    // MOTION_STEP change the cadaver mihata2025 strain and the novak2012
    // excursion by under 0.01 % and 0.01 mm.
    let arm = arm()?;
    let nerves = NerveSet::atlas(&arm)?.in_condition(BedCondition::Cadaver);
    let run = |substeps: usize| -> Found<(f64, f64)> {
        let mut motion = nerves.motion();
        let tunnel = "cubital tunnel (Osborne's band)";
        let go = |motion: &mut biomech_arm::nerves::NerveMotion, to: f64| -> Found<NerveState> {
            let from =
                motion.pose()[arm.coordinate("elbow_flexion").ok_or("no elbow")?].to_degrees();
            let n = substeps * ((to - from).abs().ceil() as usize).max(1);
            let mut last = None;
            for k in 1..=n {
                let at = from + (to - from) * k as f64 / n as f64;
                last = Some(motion.move_to(&arm, &pose(&arm, &[("elbow_flexion", at)])?)?);
            }
            Ok(last.ok_or("no step")?)
        };
        let a = go(&mut motion, 0.0)?;
        let b = go(&mut motion, 140.0)?;
        let three = (nerves.excursion_beyond(&b, "ulnar", tunnel, -0.03)?
            - nerves.excursion_beyond(&a, "ulnar", tunnel, -0.03)?)
            * 1e3;
        let strain = 100.0
            * (b.line("ulnar")
                .ok_or("")?
                .strain_between_stations("arcade of Struthers", tunnel)
                .ok_or("")?
                - a.line("ulnar")
                    .ok_or("")?
                    .strain_between_stations("arcade of Struthers", tunnel)
                    .ok_or("")?);
        Ok((three, strain))
    };
    let (coarse, fine) = (run(1)?, run(4)?);
    println!(
        "ulnar 0° → 140°, cadaver: 3 cm excursion {:.3} / {:.3} mm, Struthers-tunnel strain \
         {:.3} / {:.3} % (1° / 0.25° steps)",
        coarse.0, fine.0, coarse.1, fine.1
    );
    assert!((coarse.0 - fine.0).abs() < 0.01);
    assert!((coarse.1 - fine.1).abs() < 0.01);
    Ok(())
}

// ------------------------------------------------------------------ the committed motions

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

/// One motion: its name and its poses, and whether it has tissue states
/// (then the bed's ground moves with the tissue, the default for such a
/// motion since nerves round 3).
struct Motion {
    name: &'static str,
    poses: Vec<DVector<f64>>,
    tissue: bool,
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
        name: "tissue curl, recorded (2 kg, 20° → 110°), ground moving with the tissue",
        poses: recording
            .frames
            .iter()
            .map(|f| {
                let mut q = arm.reference_pose();
                q[arm_elbow] = f.q[elbow];
                // Tissue round 23: every other recorded coordinate too (the
                // forearm's rotation when the run turned it).
                for (name, &value) in recording.header.coordinates.iter().zip(&f.q) {
                    if let Some(index) = arm.coordinate(name) {
                        q[index] = value;
                    }
                }
                q
            })
            .collect(),
        tissue: true,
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
        tissue: false,
    });
    motions.push(Motion {
        name: "wrist 40° extension → 40° flexion (elbow 90°, 2 kg)",
        poses: along(&[
            ("elbow_flexion", 90.0, 90.0),
            ("wrist_flexion", -40.0, 40.0),
        ])?,
        tissue: false,
    });
    motions.push(Motion {
        name: "wrist 40° flexion → 40° extension (elbow 90°, 2 kg)",
        poses: along(&[
            ("elbow_flexion", 90.0, 90.0),
            ("wrist_flexion", 40.0, -40.0),
        ])?,
        tissue: false,
    });
    motions.push(Motion {
        name: "wrist 15° radial → 25° ulnar deviation (elbow 90°, 2 kg)",
        poses: along(&[
            ("elbow_flexion", 90.0, 90.0),
            ("wrist_deviation", -15.0, 25.0),
        ])?,
        tissue: false,
    });
    Ok(motions)
}

#[test]
fn the_nerves_on_the_committed_motions() -> TestResult {
    // The outputs on every committed motion, in the living bed (the
    // default), each followed from the reference pose through its frames,
    // and R18a section 5's claim that a one-way-coupled nerve is acceptable:
    // no line's moment about the elbow or the wrist exceeds 3 % of the
    // forearm's gravity moment.
    // The motions were recorded on the arm as the atlas draws it.
    let arm = Arm::atlas_as_drawn(Tendon::Rigid)?;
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
    let recording = Recording::from_bytes(RECORDED_CURL)?;
    let tissue = TissueDefinition::atlas()?;
    for motion in committed_motions(&arm)? {
        println!("\n{} ({} poses)", motion.name, motion.poses.len());
        let states: Vec<NerveState> = if motion.tissue {
            nerves.follow_recording(&arm, &recording, &tissue)?
        } else {
            let mut followed = nerves.motion();
            motion
                .poses
                .iter()
                .map(|q| followed.move_to(&arm, q))
                .collect::<Result<_, _>>()?
        };
        assert_eq!(states.len(), motion.poses.len());
        let first = &states[0];
        for (i, line) in first.lines.iter().enumerate() {
            let beyond: Vec<f64> = states
                .iter()
                .map(|s| s.lines[i].strain_beyond_in_situ)
                .collect();
            let (low, high) = beyond
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
            let peak = states
                .iter()
                .map(|s| s.lines[i].peak_strain_beyond_in_situ)
                .fold(f64::MIN, f64::max);
            let slack = states.iter().any(|s| s.lines[i].strain <= 0.0);
            let passed: Vec<&str> = states
                .iter()
                .flat_map(|s| s.lines[i].passed.iter().map(String::as_str))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect();
            let mut moment: f64 = 0.0;
            let mut tension: f64 = 0.0;
            for s in &states {
                if let Some(m) = &s.lines[i].moments {
                    for &j in &joints {
                        moment = moment.max(m[j].abs());
                    }
                }
                tension = tension.max(s.lines[i].tension.unwrap_or(0.0));
            }
            largest_share = largest_share.max(moment / gravity);
            println!(
                "  {:24} mean strain beyond in situ {:+6.2} to {:+6.2} %, local peak {:+6.2} %{}; \
                 largest tension {:.3} N, moment {:.4} N·m ({:.2} % of gravity's){}",
                line.name,
                100.0 * low,
                100.0 * high,
                100.0 * peak,
                if slack { " (goes slack)" } else { "" },
                tension,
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

/// The tunnels and sites whose excursions are compared on the recorded curl.
const CURL_SITES: [(&str, &str); 8] = [
    ("ulnar", "arcade of Struthers"),
    ("ulnar", "cubital tunnel (Osborne's band)"),
    ("ulnar", "between the heads of flexor carpi ulnaris"),
    (
        "median",
        "medial bicipital groove, with the brachial artery",
    ),
    ("median", "between the heads of pronator teres"),
    ("median", "arch of flexor digitorum superficialis"),
    ("median", "carpal tunnel, proximal"),
    ("posterior_interosseous", "arcade of Frohse"),
];

/// A motion's summary: for each line its largest local strain beyond in
/// situ (%) and largest moment about any joint (N·m); and each of
/// `CURL_SITES`' travel from the first frame to the last (mm).
type CurlSummary = (Vec<(String, f64, f64)>, Vec<f64>);

fn curl_summary(states: &[NerveState]) -> Found<CurlSummary> {
    let first = states.first().ok_or("no frames")?;
    let last = states.last().ok_or("no frames")?;
    let lines = first
        .lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let peak = states
                .iter()
                .map(|s| s.lines[i].peak_strain_beyond_in_situ)
                .fold(f64::MIN, f64::max);
            let moment = states
                .iter()
                .filter_map(|s| s.lines[i].moments.as_ref())
                .map(|m| m.amax())
                .fold(0.0, f64::max);
            (line.name.clone(), 100.0 * peak, moment)
        })
        .collect();
    let travel = CURL_SITES
        .iter()
        .map(|(line, station)| {
            Ok(1e3 * (excursion(last, line, station)? - excursion(first, line, station)?))
        })
        .collect::<Found<_>>()?;
    Ok((lines, travel))
}

#[test]
fn the_bed_moves_with_the_tissue_on_the_recorded_curl() -> TestResult {
    // Nerves rounds 3 and 4: on a motion with tissue states (the recorded
    // tissue curl, 2 kg, 20° → 110°), the bed's ground moves with the
    // tissue the nerve is embedded in. Round 4: a node the bed grips is
    // bound, in the atlas pose, only where its stretch runs through or
    // within a muscle body (`biomech_arm::nerves::embedding`, sourced row by
    // row), to that body's surface points within the nerve's radius plus
    // 2.5 mm (the deep veins' wall rule), and its ground moves by their mean
    // displacement along the nerve. On a septum, or with no structure in
    // the model, its ground is the bones'. Round 3's rule (any body within
    // reach) is printed beside it. This is the default for a recording
    // (`NerveSet::follow_recording`); here it is compared with the
    // bone-carried bed of rounds 1 and 2. The measured comparisons
    // (tomazin2026, dilley2003, mihata2025, novak2012, ...) are set motions
    // with no tissue states, so they stay on the bones' frames.
    // The motions were recorded on the arm as the atlas draws it.
    let arm = Arm::atlas_as_drawn(Tendon::Rigid)?;
    let nerves = NerveSet::atlas(&arm)?;
    let recording = Recording::from_bytes(RECORDED_CURL)?;
    let tissue = TissueDefinition::atlas()?;
    let surfaces = reference_surfaces(&tissue, &recording)?;
    let names: Vec<&str> = recording
        .header
        .bodies
        .iter()
        .map(|b| b.name.as_str())
        .collect();
    let binding = TissueBinding::new(&nerves, &arm, &names, &surfaces)?;
    let round3 = TissueBinding::to_any_body(&nerves, &arm, &names, &surfaces)?;
    for ((line, gripped, bound), (_, _, before)) in binding.counts().iter().zip(round3.counts()) {
        println!(
            "{line:24} {bound:4} of {gripped:4} gripped nodes bound to the tissue (round 3's \
             any-body rule: {before})"
        );
    }
    println!("\nby stretch (ground; nodes gripped; bound now, to; bound by round 3's rule, to):");
    let bodies = |b: &[(String, usize)]| {
        b.iter()
            .map(|(n, c)| format!("{n} {c}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    for (now, before) in binding.stretches().iter().zip(round3.stretches()) {
        assert_eq!((&now.line, &now.from), (&before.line, &before.from));
        println!(
            "  {} | {} → {} | {} | {} | {} [{}] | {} [{}]",
            now.line,
            now.from,
            now.to,
            now.ground.label(),
            now.gripped,
            now.bound,
            bodies(&now.bodies),
            before.bound,
            bodies(&before.bodies)
        );
        // Only a stretch embedded in a muscle is bound, and only to its
        // bodies.
        match now.ground {
            Ground::Muscle(allowed) => {
                for (body, _) in &now.bodies {
                    assert!(allowed.contains(&body.as_str()), "{}: {body}", now.line);
                }
            }
            _ => assert_eq!(now.bound, 0, "{} {}", now.line, now.from),
        }
    }
    // The one stretch embedded in a body the model has is bound: the median
    // nerve between the heads of pronator teres. Neurovascular round 3
    // (R31a section 1): the radial nerve's spiral groove lies on the
    // humerus's periosteum, between the triceps heads' bony origins, so it
    // is grounded on the bones and none of its nodes is bound.
    let stretch = |b: &TissueBinding, line: &str, from: &str| {
        b.stretches()
            .iter()
            .find(|s| s.line == line && s.from == from)
            .map(|s| s.bound)
            .ok_or("no stretch")
    };
    let pronator = stretch(&binding, "median", "between the heads of pronator teres")?;
    assert!(
        pronator > 0,
        "median between the pronator heads: no node bound"
    );
    assert_eq!(stretch(&binding, "radial", "spiral groove")?, 0);
    // Round 4's ground for the groove, kept as a sensitivity: the lateral
    // and medial heads of triceps.
    let triceps = TissueBinding::with_ground(
        &nerves,
        &arm,
        &names,
        &surfaces,
        ("radial", "spiral groove"),
        Ground::Muscle(&["triceps_lateral", "triceps_medial"]),
    )?;
    println!(
        "radial spiral groove: {} nodes bound now (the bones), {} with round 4's triceps ground \
         (the sensitivity)",
        stretch(&binding, "radial", "spiral groove")?,
        stretch(&triceps, "radial", "spiral groove")?
    );
    let largest = recording
        .frames
        .iter()
        .map(|f| Ok(binding.motion(&f.surfaces)?.largest()))
        .collect::<Found<Vec<f64>>>()?
        .into_iter()
        .fold(0.0, f64::max);
    println!(
        "\nlargest tissue displacement at a bound node (with the bones' motion): {:.2} mm",
        1e3 * largest
    );
    // How far the tissue moves along each bed against the bone-carried bed.
    let offsets = |binding: &TissueBinding| -> Found<Vec<(String, f64, f64)>> {
        let mut range: Vec<(String, f64, f64)> = Vec::new();
        let mut motion = nerves.motion();
        for (q, frame) in NerveSet::recording_poses(&arm, &recording)?
            .iter()
            .zip(&recording.frames)
        {
            motion.move_with_tissue(&arm, q, &binding.motion(&frame.surfaces)?)?;
            let now = motion.ground_offsets().ok_or("no ground offsets")?;
            if range.is_empty() {
                range = now;
            } else {
                for (r, (_, low, high)) in range.iter_mut().zip(now) {
                    r.1 = r.1.min(low);
                    r.2 = r.2.max(high);
                }
            }
        }
        Ok(range)
    };
    let (range, range3) = (offsets(&binding)?, offsets(&round3)?);
    for ((line, low, high), (_, low3, high3)) in range.iter().zip(&range3) {
        println!(
            "{line:24} ground offset over the curl {:+.2} to {:+.2} mm (round 3's rule {:+.2} to \
             {:+.2})",
            1e3 * low,
            1e3 * high,
            1e3 * low3,
            1e3 * high3
        );
    }
    let span = |r: &[(String, f64, f64)]| {
        r.iter().fold((0.0_f64, 0.0_f64), |(a, b), (_, l, h)| {
            (a.min(*l), b.max(*h))
        })
    };
    let ((low, high), (low3, high3)) = (span(&range), span(&range3));
    println!(
        "all lines: {:+.2} to {:+.2} mm (round 3's rule {:+.2} to {:+.2}; nerves round 3's report, \
         on the curl before tissue round 19's re-recording: −61 to +31)",
        1e3 * low,
        1e3 * high,
        1e3 * low3,
        1e3 * high3
    );
    // The sensitivity: the radial nerve's offsets and its excursions with
    // the groove on triceps, in the living bed and the cadaver bed.
    let radial = |r: &[(String, f64, f64)]| {
        r.iter()
            .find(|(l, _, _)| l == "radial")
            .map(|&(_, a, b)| (1e3 * a, 1e3 * b))
            .unwrap_or_default()
    };
    let (now, before) = (radial(&range), radial(&offsets(&triceps)?));
    println!(
        "radial ground offset over the curl: {:+.2} to {:+.2} mm on the bones (now); {:+.2} to \
         {:+.2} mm with the groove on triceps (round 4)",
        now.0, now.1, before.0, before.1
    );
    for (name, set) in [
        ("living", NerveSet::atlas(&arm)?),
        (
            "cadaver",
            NerveSet::atlas(&arm)?.in_condition(BedCondition::Cadaver),
        ),
    ] {
        let follow_with = |b: &TissueBinding| -> Found<Vec<NerveState>> {
            let mut motion = set.motion();
            NerveSet::recording_poses(&arm, &recording)?
                .iter()
                .zip(&recording.frames)
                .map(|(q, frame)| {
                    Ok(motion.move_with_tissue(&arm, q, &b.motion(&frame.surfaces)?)?)
                })
                .collect()
        };
        let travel = |states: &[NerveState], line: &str, station: &str| -> Found<f64> {
            let (first, last) = (
                states.first().ok_or("no frames")?,
                states.last().ok_or("no frames")?,
            );
            Ok(1e3 * (excursion(last, line, station)? - excursion(first, line, station)?))
        };
        let (bones, on_triceps) = (follow_with(&binding)?, follow_with(&triceps)?);
        let peak = |states: &[NerveState]| {
            states
                .iter()
                .filter_map(|s| s.line("radial"))
                .fold(f64::MIN, |a, l| a.max(100.0 * l.peak_strain_beyond_in_situ))
        };
        println!(
            "  {name} bed: radial at the lateral septum {:+.3} mm start to end (groove on triceps \
             {:+.3}); posterior interosseous at the Frohse arcade {:+.3} ({:+.3}); radial peak \
             strain beyond in situ {:+.3} % ({:+.3})",
            travel(&bones, "radial", "through the lateral septum")?,
            travel(&on_triceps, "radial", "through the lateral septum")?,
            travel(&bones, "posterior_interosseous", "arcade of Frohse")?,
            travel(&on_triceps, "posterior_interosseous", "arcade of Frohse")?,
            peak(&bones),
            peak(&on_triceps)
        );
    }
    // In the atlas shape and pose the ground is the bone-carried bed: the
    // state is the reference state.
    let rest = nerves.motion().move_with_tissue(
        &arm,
        &arm.reference_pose(),
        &binding.motion(&surfaces)?,
    )?;
    assert_eq!(rest, nerves.state(&arm, &arm.reference_pose())?);
    // A frictionless bed has no ground to drag by: the tissue changes nothing.
    let free = NerveSet::atlas(&arm)?.with_bed(Bed::FRICTIONLESS);
    let (a, b) = (
        curl_summary(&free.follow_recording(&arm, &recording, &tissue)?)?,
        curl_summary(&free.follow_recording_on_bones(&arm, &recording)?)?,
    );
    for (x, y) in a.1.iter().zip(&b.1) {
        assert!((x - y).abs() < 1e-9, "{x} {y}");
    }
    // The living bed (the default), and the cadaver bed as a sensitivity of
    // the mechanism only (the recording is of a living arm's model).
    for (name, set) in [
        ("living", NerveSet::atlas(&arm)?),
        (
            "cadaver (sensitivity only)",
            NerveSet::atlas(&arm)?.in_condition(BedCondition::Cadaver),
        ),
    ] {
        let with = curl_summary(&set.follow_recording(&arm, &recording, &tissue)?)?;
        let bones = curl_summary(&set.follow_recording_on_bones(&arm, &recording)?)?;
        println!("\n{name} bed, recorded curl: tissue ground against bone frames");
        for ((line, p, m), (_, p0, m0)) in with.0.iter().zip(&bones.0) {
            println!(
                "  {line:24} local peak strain beyond in situ {p:+.3} % (bones {p0:+.3}); largest \
                 moment {m:.4} N·m (bones {m0:.4})"
            );
        }
        for (((line, station), t), t0) in CURL_SITES.iter().zip(&with.1).zip(&bones.1) {
            println!(
                "  excursion {line} at {station}: {t:+.3} mm start to end (bones {t0:+.3}; \
                 change {:+.3})",
                t - t0
            );
        }
        if name == "living" {
            let changed = with
                .1
                .iter()
                .zip(&bones.1)
                .fold(0.0, |a: f64, (x, y)| a.max((x - y).abs()));
            assert!(
                changed > 1e-4,
                "the tissue ground changed nothing: {changed} mm"
            );
        }
    }
    Ok(())
}
