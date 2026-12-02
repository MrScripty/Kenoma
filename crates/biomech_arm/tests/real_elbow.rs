//! The arm with a real elbow (acceptance claim A6): the ulna is free in all
//! six directions on the humerus and is held by cartilage contact and
//! ligaments. Each test prints the model's values beside the published ones
//! (`reference/measurements/j_real_elbow.csv`, `h_joint_axes_and_frames.csv`)
//! and asserts what the published data are firm enough to support.
//!
//! Run with `--nocapture` to see the tables.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::integrate::{tr_bdf2, Tolerance};
use biomech::joint::statics::StaticsError;
use biomech::model::{ModelError, PathMemo, Tendon};
use biomech::task::{Target, Tracking};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::grasp::GripPlan;
use biomech_arm::grasp::{HandleContact, GRASP};
use biomech_arm::real_elbow::{
    screw_between, BodyForce, CartilageDefinition, ElbowDefinition, ElbowError, ElbowOptions,
    Loads, RealElbow, ATLAS_ELBOW_JSON,
};
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::hand::{every_10_ms, holding_weight, reference_with};
use common::{measurements, moment_arm, number, path_length, row, TestResult};
use nalgebra::{DVector, Vector3};

/// Every joint but the elbow is held in the atlas pose: upper arm hanging,
/// forearm supinated.
const HELD: [&str; 6] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "forearm_pronation",
    "wrist_flexion",
    "wrist_deviation",
];

/// The joint surfaces may overlap by at most this fraction of the combined
/// cartilage thickness: the pressure law's validity bound
/// ([`CartilageDefinition::deepest_valid_overlap`]).
///
/// Joint round J22 (2026-11-30): with the strain-stiffening law it is 0.30,
/// the measured range of the human short-time curve the law's exponent is
/// fitted to (`robinson2016cartilage`, 0-30 % at 20 %/s; R51a). It is not a
/// loosened measured test: the 0.25 the large-strain law keeps was chosen
/// on 2026-11-13 for the linear law ("beyond a quarter, the linear pressure
/// law and the neglect of the layers' spreading are no longer good"), and
/// under the large-strain law it is a cap of 3.70 MPa, which `kahmann2023`'s
/// own elbows passed (10.1 ± 3.3 MPa at 1000 N, extrapolated film). Joint
/// round J21 traced where the 0.25 came from; no measurement sets it.
fn overlap_bound(cartilage: &CartilageDefinition) -> f64 {
    cartilage.deepest_valid_overlap()
}

/// The atlas elbow, or with `ELBOW_DEFINITION=seated` the seated one
/// (issue I16; `models/arm/elbow-seated.json`), or with a path ending in
/// `.json` an elbow read from that file (a survey's variant, joint round
/// J21).
fn definitions() -> Result<(ArmDefinition, ElbowDefinition), Box<dyn Error>> {
    let elbow = match std::env::var("ELBOW_DEFINITION").as_deref() {
        Ok("seated") => ATLAS_SEATED_ELBOW_JSON.to_owned(),
        Ok("atlas") | Err(_) => ATLAS_ELBOW_JSON.to_owned(),
        Ok(path) if path.ends_with(".json") => std::fs::read_to_string(path)?,
        Ok(other) => {
            return Err(format!("ELBOW_DEFINITION={other}: atlas, seated or a .json path").into())
        }
    };
    // `KENOMA_ARM_JSON=<path>` reads the arm from a file in place of the
    // committed one, for surveys of a variant (joint round J21 traced the
    // curl's overlap by taking stage 4b's muscles back one group at a time).
    let arm = match std::env::var("KENOMA_ARM_JSON") {
        Ok(path) => serde_json::from_str(&std::fs::read_to_string(path)?)?,
        Err(_) => serde_json::from_str(ATLAS_ARM_JSON)?,
    };
    Ok((arm, serde_json::from_str(&elbow)?))
}

/// `options` with the optional ligament groups named in `ELBOW_GROUPS`
/// (comma-separated; the seated elbow's `pb_fan`, `pb_wrap`, `pb_wrap_late`, `extensor`, `capsule`,
/// `capsule_lead`).
fn grouped(options: &ElbowOptions) -> ElbowOptions {
    let mut options = options.clone();
    // ELBOW_NOTCH=congruent leaves out the seated notch's incongruity
    // (joint round 3).
    if std::env::var("ELBOW_NOTCH").as_deref() == Ok("congruent") {
        options.congruent_notch = true;
    }
    // ELBOW_RADIUS=rigid leaves out the seated radius's play in its ring
    // (joint round 4: on by default for the seated elbow).
    if std::env::var("ELBOW_RADIUS").as_deref() == Ok("rigid") {
        options.rigid_radius = true;
    }
    if let Ok(groups) = std::env::var("ELBOW_GROUPS") {
        options.ligament_groups.extend(
            groups
                .split(',')
                .filter(|g| !g.is_empty())
                .map(String::from),
        );
    }
    options
}

/// The arm with its real elbow, other joints held, with or without gravity.
fn elbow(options: &ElbowOptions, gravity: bool) -> Result<RealElbow, Box<dyn Error>> {
    let (mut arm, elbow) = definitions()?;
    if !gravity {
        arm.gravity = [0.0; 3];
    }
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        elbow,
        Tendon::Rigid,
        &grouped(options),
    )?)
}

fn at_flexion(elbow: &RealElbow, degrees: f64) -> DVector<f64> {
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    q[elbow.coordinates.flexion] = degrees.to_radians();
    // The grasp, when the hand holds a weight in it, closed on the handle.
    if let Some(index) = elbow.arm.coordinate(GRASP) {
        q[index] = elbow.arm.coordinates[index].reference;
    }
    q
}

/// `arm` holding the curl's weight in the hand as `KENOMA_HAND` says (in
/// the grasp by default), the squeeze planned for the curl from 20° to 110°
/// in 1 s on the hinged arm (following the load by the grip law since grasp
/// round 3: the plan, when there is one, steers the grasp's target).
fn held_weight(arm: ArmDefinition) -> Result<(ArmDefinition, Option<GripPlan>), Box<dyn Error>> {
    let (duration, hold) = (1.0, 0.5);
    holding_weight(
        arm,
        LOAD,
        |arm, t| {
            let bend = 20.0 + 90.0 * biomech::task::minimum_jerk(t / duration).0;
            reference_with(arm, &[("elbow_flexion", bend)])
        },
        &every_10_ms(duration + hold),
        duration,
    )
}

/// `target` (of the tracked coordinates, the grasp at `slot`) with the
/// grasp's angle the grip plan gives at `time`.
fn steered(grip: &Option<GripPlan>, mut target: Target, slot: usize, time: f64) -> Target {
    if let Some(plan) = grip {
        let (q, qd, qdd) = plan.angle(time, None);
        target.q[slot] = q;
        target.qd[slot] = qd;
        target.qdd[slot] = qdd;
    }
    target
}

/// Settled poses at each flexion angle (degrees), each started from the last.
fn sweep(
    elbow: &RealElbow,
    loads: &Loads,
    angles: &[f64],
) -> Result<Vec<DVector<f64>>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut q = at_flexion(elbow, 0.0);
    let mut poses = Vec::with_capacity(angles.len());
    for angle in angles {
        q[c.flexion] = angle.to_radians();
        q = elbow.settle(&q, &c.loose(), loads)?.q;
        poses.push(q.clone());
    }
    Ok(poses)
}

fn published(key: &str) -> Result<(f64, Option<f64>), Box<dyn Error>> {
    let rows = measurements("j_real_elbow.csv")?;
    let found = row(&rows, "key", key)?;
    Ok((number(found, "value")?, number(found, "sd").ok()))
}

/// The native anterior bundle's failure strain pooled over the two
/// marker-strain series (elbow ligament round LG1; R36a): the
/// subject-weighted mean of paletta2006's (via looney2026) and
/// jordan2021thesis's, with the pooled SD that keeps the spread between
/// them. Neither reports its donors' sex, so the sexes cannot be weighted.
fn pooled_failure_strain() -> Result<(f64, Option<f64>), Box<dyn Error>> {
    let rows = measurements("j_real_elbow.csv")?;
    let mut groups = Vec::new();
    for key in [
        "failure_strain_anterior_bundle",
        "failure_strain_anterior_bundle_tensile",
    ] {
        let found = row(&rows, "key", key)?;
        groups.push((
            number(found, "n")?,
            number(found, "value")?,
            number(found, "sd")?,
        ));
    }
    let total: f64 = groups.iter().map(|(n, _, _)| n).sum();
    let mean = groups.iter().map(|(n, m, _)| n * m).sum::<f64>() / total;
    let squares: f64 = groups
        .iter()
        .map(|(n, m, s)| (n - 1.0) * s * s + n * (m - mean).powi(2))
        .sum();
    Ok((mean, Some((squares / (total - 1.0)).sqrt())))
}

#[test]
fn the_joint_surfaces_fit_the_atlas_humerus_within_half_a_millimetre() -> TestResult {
    let (_, elbow) = definitions()?;
    let fits = &elbow.fits;
    println!(
        "trochlea: {} points, rms {:.2} mm; capitellum: {} points, rms {:.2} mm; axis {:.2}° and {:.2} mm from the hinge axis",
        fits.trochlea_points,
        1e3 * fits.trochlea_rms,
        fits.capitellum_points,
        1e3 * fits.capitellum_rms,
        fits.axis_angle_to_hinge.to_degrees(),
        1e3 * fits.axis_offset_from_hinge
    );
    println!(
        "atlas ulna notch: {} points, {:.2} mm (mean; {:.2} to {:.2}) outside the trochlea's bone; seated by a move of {:.1} mm and {:.1}° it would fit a parallel surface {:.2} mm out to {:.2} mm rms",
        fits.notch_points,
        1e3 * fits.notch_space_mean,
        1e3 * fits.notch_space_min,
        1e3 * fits.notch_space_max,
        1e3 * fits.notch_seated_shift,
        fits.notch_seated_turn.to_degrees(),
        1e3 * fits.notch_seated_space,
        1e3 * fits.notch_seated_rms
    );
    println!(
        "atlas radial head: {} points, {:.2} mm (mean; {:.2} to {:.2}) from the capitellum's bone",
        fits.dish_points,
        1e3 * fits.dish_space_mean,
        1e3 * fits.dish_space_min,
        1e3 * fits.dish_space_max
    );
    // The humeral surfaces are fitted; half a millimetre is the size of the
    // landmark fits of the atlas itself (0.35 to 0.57 mm).
    assert!(fits.trochlea_rms < 0.5e-3 && fits.trochlea_points >= 100);
    assert!(fits.capitellum_rms < 0.5e-3 && fits.capitellum_points >= 50);
    // The notch of the atlas ulna runs parallel to the trochlea (it fits a
    // surface parallel to it to half a millimetre once seated) but is not
    // seated in the atlas pose, and the atlas leaves more room than
    // published cartilage fills. These are properties of the atlas that the
    // model does not hide: the mating surfaces are constructed.
    assert!(fits.notch_seated_rms < 0.6e-3);
    let cartilage = elbow.humeroulnar.cartilage.thickness;
    assert!(fits.notch_space_mean > cartilage && fits.dish_space_min > cartilage);
    Ok(())
}

#[test]
fn with_its_loose_coordinates_at_zero_the_real_elbow_is_the_hinged_arm() -> TestResult {
    let (arm, _) = definitions()?;
    let hinged = Arm::assemble(arm.holding(&HELD), Tendon::Rigid)?;
    let real = elbow(&ElbowOptions::default(), true)?;
    assert_eq!(real.arm.coordinates.len(), 6);
    assert_eq!(real.arm.model.muscles().len(), hinged.model.muscles().len());
    // Three slides, then the hinge's own coordinate, then two more turns.
    assert_eq!(
        real.arm.coordinates[real.coordinates.flexion],
        hinged.coordinates[0]
    );
    for angle in [0.0, 35.0, 90.0, 140.0] {
        let q = common::pose(&hinged, &[("elbow_flexion", angle)])?;
        let loose = at_flexion(&real, angle);
        // Every muscle has the same length, and the same flexion moment
        // arm, including the triceps heads whose wrapping cylinders the
        // real elbow carries on the ulna instead of the humerus.
        for muscle in hinged.model.muscles() {
            let (on_hinge, on_real) = (
                path_length(&hinged, &muscle.name, &q)?,
                path_length(&real.arm, &muscle.name, &loose)?,
            );
            assert!(
                (on_hinge - on_real).abs() < 1e-12,
                "{} at {angle}°: {on_hinge} m against {on_real} m",
                muscle.name
            );
            let (on_hinge, on_real) = (
                moment_arm(&hinged, &muscle.name, "elbow_flexion", &q)?,
                moment_arm(&real.arm, &muscle.name, "elbow_flexion", &loose)?,
            );
            assert!((on_hinge - on_real).abs() < 1e-12, "{}", muscle.name);
        }
        // The hand is in the same place.
        let wrist = |arm: &Arm, q: &DVector<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
            let mark = arm
                .definition
                .landmarks
                .iter()
                .find(|mark| mark.name == "wrist_centre")
                .ok_or("no wrist landmark")?;
            let body = arm.body(&mark.body).ok_or("no body for the wrist")?;
            let kinematics = arm.model.skeleton().kinematics(q)?;
            Ok(arm.carried(body, &Vector3::from(mark.at), &kinematics)?)
        };
        assert!((wrist(&hinged, &q)? - wrist(&real.arm, &loose)?).norm() < 1e-12);
    }
    // No cylinder is moved to the ulna: no muscle has a surface on a
    // different body than in the hinged arm. (A muscle may have a surface on
    // the ulna of its own, as pronator quadratus has, and since elbow round
    // E4 the three heads of triceps, which wrap the olecranon; that is not
    // a move.) Re-pinned in elbow round E4 (a statement of the model's own
    // construction): until then the triceps heads' cylinders about the axis
    // were fixed to the humerus, and the real elbow moved those three, and
    // only those, to the ulna.
    let moved: Vec<&str> = real
        .arm
        .definition
        .muscles
        .iter()
        .zip(&hinged.definition.muscles)
        .filter(|(on_real, on_hinge)| {
            on_real
                .wraps
                .iter()
                .zip(&on_hinge.wraps)
                .any(|(a, b)| a.body != b.body)
        })
        .map(|(muscle, _)| muscle.name.as_str())
        .collect();
    assert!(moved.is_empty(), "{moved:?}");
    for (on_real, on_hinge) in real
        .arm
        .definition
        .muscles
        .iter()
        .zip(&hinged.definition.muscles)
    {
        for (a, b) in on_real.wraps.iter().zip(&on_hinge.wraps) {
            assert!(a.body == b.body || a.body == "ulna", "{}", on_real.name);
        }
    }
    Ok(())
}

/// How the ulna's motion between successive poses compares with a turn
/// about the hinge axis of the arm definition.
struct AxisReport {
    /// Largest angle between an instantaneous axis and the hinge axis, in radians.
    angle_to_hinge: f64,
    /// Largest distance of an instantaneous axis from the elbow centre, in metres.
    offset_from_hinge: f64,
    /// Largest angle between two instantaneous axes, in radians.
    wander_angle: f64,
    /// Largest distance between two instantaneous axes at the elbow, in metres.
    wander_offset: f64,
}

fn axis_report(elbow: &RealElbow, poses: &[DVector<f64>]) -> Result<AxisReport, Box<dyn Error>> {
    let origin = |name: &str| {
        elbow
            .arm
            .body(name)
            .map(|body| body.reference_origin)
            .ok_or("missing body")
    };
    // With the shoulder held the humerus's frame is parallel to the world.
    let centre = origin("ulna")? - origin("humerus")?;
    let hinge = Vector3::from(elbow.definition.joints[3].axis).normalize();
    let mut screws = Vec::new();
    for pair in poses.windows(2) {
        let (from, to) = (
            elbow.ulna_on_humerus(&pair[0])?,
            elbow.ulna_on_humerus(&pair[1])?,
        );
        let screw = screw_between(&from, &to).ok_or("the ulna did not turn")?;
        // The point of the axis nearest the elbow centre.
        let foot = screw.point + screw.axis * (centre - screw.point).dot(&screw.axis);
        screws.push((screw.axis, foot));
    }
    let mut report = AxisReport {
        angle_to_hinge: 0.0,
        offset_from_hinge: 0.0,
        wander_angle: 0.0,
        wander_offset: 0.0,
    };
    let between = |a: &Vector3<f64>, b: &Vector3<f64>| a.dot(b).abs().min(1.0).acos();
    for (index, (axis, foot)) in screws.iter().enumerate() {
        report.angle_to_hinge = report.angle_to_hinge.max(between(axis, &hinge));
        report.offset_from_hinge = report.offset_from_hinge.max((foot - centre).norm());
        for (other, other_foot) in &screws[..index] {
            report.wander_angle = report.wander_angle.max(between(axis, other));
            report.wander_offset = report.wander_offset.max((foot - other_foot).norm());
        }
    }
    Ok(report)
}

#[test]
fn the_joint_stays_congruent_and_turns_about_one_axis_through_flexion() -> TestResult {
    // Bottlang et al. 2000 (read in full): in seven cadaver elbows moved
    // passively the instantaneous axis wandered by 2.6° to 5.7° and by 1.4
    // to 2.0 mm over the range of motion.
    let table = measurements("h_joint_axes_and_frames.csv")?;
    let wander = |quantity: &str| -> Result<f64, Box<dyn Error>> {
        number(row(&table, "quantity", quantity)?, "si_value")
    };
    let measured_angle = wander(
        "elbow flexion axis: excursion in orientation over the range of motion, horizontal plane",
    )?;
    let measured_shift =
        wander("elbow flexion axis: translation over the range of motion, frontal plane")?;

    let angles: Vec<f64> = (1..=14).map(|step| 10.0 * f64::from(step)).collect();
    let (arm, _) = definitions()?;
    // The forearm's long axis, pointing towards the elbow, and the wrist.
    let forearm = arm
        .bodies
        .iter()
        .find(|body| body.name == "radius")
        .and_then(|body| body.joints.first())
        .map(|joint| Vector3::from(joint.axis))
        .ok_or("the radius has no rotation axis")?;
    let wrist = arm
        .landmarks
        .iter()
        .find(|mark| mark.name == "wrist_centre")
        .map(|mark| Vector3::from(mark.at))
        .ok_or("no wrist landmark")?;
    // Bottlang's elbows were cadavers moved passively: the muscles carry
    // nothing here unless given (passive round M1, like for like).
    let with_gravity = elbow(&ElbowOptions::cadaver(), true)?;
    // 134 N along the forearm, the load of a cadaver study of how the
    // forearm bones share an axial load (Markolf et al. 1998, abstract).
    let axial = Loads {
        body_forces: vec![BodyForce {
            body: "radius".into(),
            at: wrist,
            force: forearm * 134.0,
            follows: true,
        }],
        ..Loads::default()
    };
    // Constant muscle tensions of an elbow model's passive-flexion test:
    // 40 N in the triceps and 20 N in the brachialis (Rahman, Cil &
    // Stylianou 2018, read in full); the triceps tension is shared equally
    // between its three heads here.
    let tension = |name: &str| match name {
        "brachialis" => 20.0,
        "triceps_long" | "triceps_lateral" | "triceps_medial" => 40.0 / 3.0,
        _ => 0.0,
    };
    let pulled = Loads {
        muscle_tensions: with_gravity
            .arm
            .model
            .muscles()
            .iter()
            .map(|muscle| tension(&muscle.name))
            .collect(),
        ..Loads::default()
    };
    let c = with_gravity.coordinates;
    let thickness = [
        with_gravity.definition.humeroulnar.cartilage.thickness,
        with_gravity.definition.humeroradial.cartilage.thickness,
    ];
    let play = with_gravity.definition.humeroulnar.clearance;
    println!(
        "published wander of the axis (Bottlang 2000): up to {:.1}° and {:.1} mm",
        measured_angle.to_degrees(),
        1e3 * measured_shift
    );
    for (label, loads, loaded) in [
        ("relaxed, forearm hanging", &Loads::default(), false),
        ("134 N along the forearm", &axial, true),
        ("triceps 40 N, brachialis 20 N", &pulled, true),
    ] {
        let poses = sweep(&with_gravity, loads, &angles)?;
        let (mut deepest, mut widest, mut slide, mut turn): (f64, f64, f64, f64) =
            (0.0, 0.0, 0.0, 0.0);
        let mut least_force = f64::INFINITY;
        for q in &poses {
            let state = with_gravity.state(q)?;
            let radial = state.humeroradial.ok_or("no radial head")?;
            deepest = deepest
                .max(state.humeroulnar.peak_depth / thickness[0])
                .max(radial.peak_depth / thickness[1]);
            widest = widest.max(state.humeroulnar.smallest_gap);
            least_force = least_force.min(state.joint_force().norm());
            for index in c.slides {
                slide = slide.max(q[index].abs());
            }
            turn = turn.max(q[c.valgus].abs()).max(q[c.axial].abs());
        }
        let axis = axis_report(&with_gravity, &poses)?;
        // The whole motion from the first pose to the last as one screw.
        let ends = [poses[0].clone(), poses[poses.len() - 1].clone()];
        let whole = axis_report(&with_gravity, &ends)?;
        println!(
            "{label}: deepest overlap {:.1} % of the cartilage; widest humero-ulnar gap {:.2} mm; least joint force {:.1} N; slides up to {:.2} mm, valgus and axial turns up to {:.1}°; the whole motion is a turn about an axis {:.2}° and {:.2} mm from the hinge axis; from one 10° step to the next the axis lies within {:.2}° and {:.2} mm of the hinge axis and wanders by {:.2}° and {:.2} mm",
            100.0 * deepest,
            1e3 * widest,
            least_force,
            1e3 * slide,
            turn.to_degrees(),
            whole.angle_to_hinge.to_degrees(),
            1e3 * whole.offset_from_hinge,
            axis.angle_to_hinge.to_degrees(),
            1e3 * axis.offset_from_hinge,
            axis.wander_angle.to_degrees(),
            1e3 * axis.wander_offset
        );
        // Congruent: no deep overlap, and the notch never leaves the
        // trochlea by more than the play built into the joint.
        let bound = overlap_bound(&with_gravity.definition.humeroulnar.cartilage);
        assert!(
            deepest < bound,
            "{label}: overlap {deepest} of the thickness, past {bound}"
        );
        assert!(widest <= play + 1e-6, "{label}: gap {widest} m");
        if loaded {
            assert!(
                least_force > 1.0,
                "{label}: the surfaces bear on each other"
            );
        }
        // Not dislocated: the five loose coordinates stay small. The turns
        // include the 2.7° between the fitted axis and the hinge axis.
        assert!(slide < 2e-3, "{label}: slid {slide} m");
        assert!(turn < 8.0_f64.to_radians(), "{label}: turned {turn} rad");
        // Taken as a whole, the motion is a turn about an axis no further
        // from the atlas's hinge axis than the axis of a cadaver elbow
        // wanders, and from step to step the axis wanders no more than a
        // cadaver elbow's does. (The step-to-step axes themselves are
        // printed: with the forearm hanging relaxed they stray up to about
        // 7° from the hinge axis, more than the 5.7° of the wander.)
        assert!(whole.angle_to_hinge <= measured_angle, "{label}");
        assert!(whole.offset_from_hinge <= measured_shift, "{label}");
        assert!(axis.wander_angle <= measured_angle && axis.wander_offset <= measured_shift);
    }
    Ok(())
}

/// Strain of every bundle in pose `q`, by name.
fn strains(elbow: &RealElbow, q: &DVector<f64>) -> Result<Vec<(String, f64)>, Box<dyn Error>> {
    Ok(elbow
        .state(q)?
        .ligaments
        .into_iter()
        .map(|(name, bundle)| (name, bundle.strain))
        .collect())
}

fn strain_of(found: &[(String, f64)], name: &str) -> Result<f64, Box<dyn Error>> {
    found
        .iter()
        .find(|(bundle, _)| bundle == name)
        .map(|(_, strain)| *strain)
        .ok_or_else(|| format!("no bundle {name}").into())
}

/// Largest strain of every bundle with a published failure strain, as a
/// fraction of that strain, over unloaded flexion and under 2 N·m of varus
/// and valgus moment at the given angles; the largest strain of the lateral
/// bundles is returned second.
fn strain_survey(angles: &[f64]) -> Result<(f64, f64), Box<dyn Error>> {
    let elbow = elbow(&ElbowOptions::cadaver(), false)?;
    let c = elbow.coordinates;
    let (mut worst, mut lateral): (f64, f64) = (0.0, 0.0);
    for (label, moment) in [
        ("unloaded", 0.0),
        ("valgus 2 N·m", 2.0),
        ("varus 2 N·m", -2.0),
    ] {
        let loads = Loads {
            coordinate_forces: vec![(c.valgus, moment)],
            ..Loads::default()
        };
        for (angle, q) in angles.iter().zip(sweep(&elbow, &loads, angles)?) {
            let found = strains(&elbow, &q)?;
            let list: Vec<String> = found
                .iter()
                .map(|(_, strain)| format!("{:+5.1}", 100.0 * strain))
                .collect();
            println!("{label:13} {angle:5.1}°: {}", list.join(" "));
            for (ligament, (_, strain)) in elbow.definition.ligaments.iter().zip(&found) {
                match ligament.failure_strain {
                    Some(limit) => worst = worst.max(strain / limit),
                    None => lateral = lateral.max(*strain),
                }
            }
        }
    }
    Ok((worst, lateral))
}

#[test]
fn ligament_strains_follow_the_published_pattern_and_stay_below_failure() -> TestResult {
    let (failure, failure_sd) = pooled_failure_strain()?;
    let (gauge, _) = published("failure_strain_anterior_bundle_gauge")?;
    let free = elbow(&ElbowOptions::cadaver(), false)?;
    for ligament in &free.definition.ligaments {
        // The definition carries the pooled measured failure strain it is
        // held to, rounded to 0.1 % (an optional group, such as the
        // posterior-bundle fan, may carry a derived one, labelled in its
        // provenance).
        if let Some(limit) = ligament.failure_strain {
            assert!(
                (limit - failure).abs() < 5e-4 || ligament.group.is_some(),
                "{}: {limit} against the pooled {failure}",
                ligament.name
            );
        }
    }
    println!(
        "strain in % (columns: {})",
        free.definition
            .ligaments
            .iter()
            .map(|ligament| ligament.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let angles: Vec<f64> = (1..=13).map(|step| 10.0 * f64::from(step)).collect();
    let (worst, lateral) = strain_survey(&angles)?;
    println!(
        "largest strain of a medial bundle: {:.0} % of the strain at failure ({:.1} %, SD {:.1} %; a strain-gauge study gives {:.1} %); largest strain of a lateral bundle {:.1} % (no failure strain was read for the lateral ligaments)",
        100.0 * worst,
        100.0 * failure,
        100.0 * failure_sd.unwrap_or(f64::NAN),
        100.0 * gauge,
        100.0 * lateral
    );
    // From 10° to 130° of flexion, unloaded and under 2 N·m either way, no
    // medial bundle reaches the strain at which the anterior bundle failed.
    // Checked after the pattern below (elbow ligament round LG1), so that a
    // failure here does not hide the pattern's own result.
    let below_failure = worst < 1.0;

    // The pattern through unloaded flexion.
    let poses = sweep(&free, &Loads::default(), &angles)?;
    let history = |name: &str| -> Result<Vec<f64>, Box<dyn Error>> {
        poses
            .iter()
            .map(|q| strain_of(&strains(&free, q)?, name))
            .collect()
    };
    let range = |values: &[f64]| {
        values.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - values.iter().copied().fold(f64::INFINITY, f64::min)
    };
    let front = history("mcl_anterior_bundle_anterior_band")?;
    let rear = history("mcl_anterior_bundle_posterior_band")?;
    let posterior = history("mcl_posterior_bundle")?;
    let radial = history("lcl_radial")?;
    // The anterior band is taut through the arc (Regan et al. 1991,
    // abstract) and changes less than the posterior band (Jackson et al.
    // 2016, abstract: the anterior band nearly isometric).
    assert!(front.iter().all(|strain| *strain > -0.005), "{front:?}");
    assert!(range(&front) < 0.5 * range(&rear));
    // The posterior band tightens with flexion (Jackson et al. 2016) and is
    // slack in extension, taut in deep flexion. Terzini et al. 2017 (Table
    // I) give it as active from 85°; in the unloaded model it comes taut
    // later, which is printed below.
    assert!(
        rear.windows(2).take(9).all(|pair| pair[1] > pair[0]),
        "{rear:?}"
    );
    assert!(rear[2] < 0.0 && rear[12] > 0.0, "{rear:?}");
    let taut_from = |values: &[f64]| {
        values
            .iter()
            .rposition(|strain| *strain < 0.0)
            .map_or(angles[0], |last_slack| {
                angles[(last_slack + 1).min(angles.len() - 1)]
            })
    };
    println!(
        "unloaded: the posterior band of the anterior bundle is taut from {:.0}° (published: active from 85°), the posterior bundle from {:.0}° (published: active from 80°)",
        taut_from(&rear),
        taut_from(&posterior)
    );
    // The posterior bundle is slack until the elbow is well flexed and taut
    // in deep flexion (Regan et al. 1991 and Fuss 1991, abstracts).
    assert!(
        posterior[2..8].iter().all(|strain| *strain < 0.0),
        "{posterior:?}"
    );
    assert!(posterior[12] > 0.02, "{posterior:?}");
    // The radial collateral ligament keeps its length through flexion
    // (Morrey & An 1985, abstract): here within 2.5 % of it.
    assert!(range(&radial) < 0.025, "{radial:?}");
    assert!(
        below_failure,
        "a medial bundle reaches {worst} of failure strain"
    );
    Ok(())
}

#[test]
#[ignore = "fails: beyond about 137° of flexion under a 2 N·m varus moment the posterior bundle is strained past the anterior bundle's failure strain"]
fn ligament_strains_stay_below_failure_to_the_end_of_flexion() -> TestResult {
    // The same survey carried to the end of the elbow's range (144.6°,
    // the passive range the arm definition takes from the CDC study).
    let range_end = {
        let elbow = elbow(&ElbowOptions::cadaver(), false)?;
        elbow.arm.coordinates[elbow.coordinates.flexion].range[1]
    };
    let angles = [135.0, 140.0, range_end.to_degrees()];
    let (worst, _) = strain_survey(&angles)?;
    assert!(
        worst < 1.0,
        "a medial bundle reaches {worst} of failure strain"
    );
    Ok(())
}

/// Valgus rotation (degrees, valgus positive) from rest to a moment (N·m,
/// valgus positive) at a flexion angle, without gravity; `None` when no
/// balance exists: the joint opens without limit, until the solver gives up
/// or a ligament's path runs through the bone it should pass round.
fn laxity(elbow: &RealElbow, angle: f64, moment: f64) -> Result<Option<f64>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let apart = |error: &ElbowError| {
        matches!(
            error,
            ElbowError::Statics(StaticsError::NotConverged { .. } | StaticsError::Element(_))
        )
    };
    let rest = match elbow.settle(&at_flexion(elbow, angle), &c.loose(), &Loads::default()) {
        Ok(found) => found.q,
        Err(error) if apart(&error) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let loads = Loads {
        coordinate_forces: vec![(c.valgus, moment)],
        ..Loads::default()
    };
    match elbow.settle(&rest, &c.loose(), &loads) {
        Ok(found) => Ok(Some((found.q[c.valgus] - rest[c.valgus]).to_degrees())),
        Err(error) if apart(&error) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn shown(value: Option<f64>) -> String {
    value.map_or_else(|| "no limit".into(), |degrees| format!("{degrees:+.2}°"))
}

#[test]
fn valgus_and_varus_laxity_compared_with_cadaver_measurements() -> TestResult {
    let cut = |names: &[&str]| ElbowOptions {
        cut: names.iter().map(|name| name.to_string()).collect(),
        ..ElbowOptions::cadaver()
    };
    let intact = elbow(&ElbowOptions::cadaver(), false)?;
    let without_anterior = elbow(&cut(&["mcl_anterior_bundle"]), false)?;
    let without_medial = elbow(&cut(&["mcl"]), false)?;
    let without_lateral = elbow(&cut(&["lcl"]), false)?;
    let without_head = elbow(
        &ElbowOptions {
            radial_head: false,
            ..ElbowOptions::cadaver()
        },
        false,
    )?;
    let (mean, _) = published("valgus_intact_mean")?;
    let mut total = 0.0;
    println!(
        "2 N·m about the valgus axis, humerus fixed, no gravity, forearm supinated as in the atlas"
    );
    for angle in [30.0, 60.0, 90.0, 120.0] {
        let (measured, sd) = published(&format!("valgus_intact_{angle:.0}"))?;
        let sd = sd.ok_or("the intact laxity has a spread")?;
        let (gain, _) = published(&format!("valgus_gain_{angle:.0}"))?;
        let valgus = laxity(&intact, angle, 2.0)?.ok_or("the intact elbow has a balance")?;
        let varus = laxity(&intact, angle, -2.0)?.ok_or("the intact elbow has a balance")?;
        let opened = laxity(&without_anterior, angle, 2.0)?;
        let unheld = laxity(&without_medial, angle, 2.0)?;
        let unheld_laterally = laxity(&without_lateral, angle, -2.0)?;
        println!(
            "{angle:3.0}°: intact valgus {valgus:+.2}° (measured {measured:.2}°, SD {sd:.2}, Liu 2022); varus {varus:+.2}°; anterior bundle cut: valgus {} (gain {}, measured gain {gain:.1}°, Callaway 1997 as quoted by Labott 2018); whole medial ligament cut: {}; lateral ligament cut: varus {}; without the radial head: valgus {}",
            shown(opened),
            shown(opened.map(|after| after - valgus)),
            shown(unheld),
            shown(unheld_laterally),
            shown(laxity(&without_head, angle, 2.0)?),
        );
        total += valgus / 4.0;
        // Intact valgus laxity within two standard deviations of the mean
        // of eight cadaver elbows (Liu et al. 2022, read in full). The gap
        // between the joint surfaces was chosen after a first comparison
        // with this measurement (see elbow-spec.toml), so this is a check
        // that the choice holds, not an independent test.
        assert!(
            (valgus - measured).abs() <= 2.0 * sd,
            "{angle}°: valgus {valgus}°, measured {measured}° (SD {sd})"
        );
        // Varus: the forearm goes the other way, and by no more than a few degrees.
        assert!(varus < 0.0 && varus > -6.0, "{angle}°: varus {varus}°");
        // Cutting the anterior bundle lets the elbow open further in valgus
        // at every angle (Callaway et al. 1997). How much further is
        // printed, not asserted: the measured gains were read second-hand
        // without their spread, and the model has no capsule to take over.
        assert!(opened.is_none_or(|after| after > valgus + 0.5), "{angle}°");
        // With the whole medial or the whole lateral ligament cut the
        // elbow opens further still, or without limit.
        assert!(unheld.is_none_or(|after| after > valgus));
        assert!(unheld_laterally.is_none_or(|after| after < varus));
    }
    println!(
        "mean intact valgus laxity over the four angles {total:.2}° (measured {mean:.1}°, Callaway 1997, abstract)"
    );
    // How the intact laxity at 60° depends on the gap between the surfaces.
    for gap in [0.0, 2.5e-4, 5e-4] {
        let options = ElbowOptions {
            clearance: Some(gap),
            ..ElbowOptions::cadaver()
        };
        let varied = elbow(&options, false)?;
        println!(
            "gap {:.2} mm between both pairs of surfaces: intact valgus at 60° {}, varus {}",
            1e3 * gap,
            shown(laxity(&varied, 60.0, 2.0)?),
            shown(laxity(&varied, 60.0, -2.0)?)
        );
    }
    Ok(())
}

/// The two bands of the line model's anterior bundle.
const ANTERIOR_BANDS: [&str; 2] = [
    "mcl_anterior_bundle_anterior_band",
    "mcl_anterior_bundle_posterior_band",
];

#[test]
#[ignore = "a sensitivity for the report (about a minute): run with --ignored --nocapture; logged in docs/plans/accurate-arm-baseline/reports/ligaments-lg1.md"]
fn sensitivity_of_the_valgus_laxity_to_the_anterior_bundle_stiffness() -> TestResult {
    // Elbow ligament round LG1: the anterior bundle's stiffness is the
    // measured mean derived from reynolds2024 (42.7 +/- 24.9 N/mm on the
    // body's section; ligament-spec.toml). Its spread is wide, so the
    // laxity is printed at minus and plus one SD and at the former 72.3
    // N/mm (Regan 1991, second-hand): a sensitivity, not a fit. Nothing is
    // asserted beyond the direction (a stiffer bundle opens less).
    let (arm, built) = definitions()?;
    let built_total: f64 = built
        .ligaments
        .iter()
        .filter(|ligament| ANTERIOR_BANDS.contains(&ligament.name.as_str()))
        .map(|ligament| ligament.stiffness)
        .sum();
    assert!(built_total > 0.0, "the definition has the two bands");
    println!(
        "2 N·m about the valgus axis, humerus fixed, no gravity; anterior bundle built at {:.1} N/mm (two bands)",
        1e-3 * built_total
    );
    let mut previous: Option<Vec<f64>> = None;
    for total in [17.9e3, 42.7e3, 67.6e3, 72.3e3] {
        let mut varied = built.clone();
        for ligament in &mut varied.ligaments {
            if ANTERIOR_BANDS.contains(&ligament.name.as_str()) {
                ligament.stiffness *= total / built_total;
            }
        }
        let mut held = arm.clone();
        held.gravity = [0.0; 3];
        let elbow = RealElbow::assemble(
            held.holding(&HELD),
            varied,
            Tendon::Rigid,
            &grouped(&ElbowOptions::cadaver()),
        )?;
        let mut valgus_row = Vec::new();
        for angle in [30.0, 60.0, 90.0, 120.0] {
            let (measured, _) = published(&format!("valgus_intact_{angle:.0}"))?;
            let valgus = laxity(&elbow, angle, 2.0)?.ok_or("the intact elbow has a balance")?;
            println!(
                "  {:5.1} N/mm, {angle:3.0}°: valgus {valgus:+.2}° (liu2022mcl {measured:.2}°)",
                1e-3 * total
            );
            valgus_row.push(valgus);
        }
        if let Some(softer) = &previous {
            for (stiffer, soft) in valgus_row.iter().zip(softer) {
                assert!(*stiffer <= soft + 1e-3, "{valgus_row:?} against {softer:?}");
            }
        }
        previous = Some(valgus_row);
    }
    Ok(())
}

#[test]
fn flexion_moment_arms_match_the_hinged_arm() -> TestResult {
    let (arm, _) = definitions()?;
    let hinged = Arm::assemble(arm.holding(&HELD), Tendon::Rigid)?;
    // The joint's own kinematics against the hinge: the loose coordinates
    // settle under gravity and the joint alone, without the relaxed
    // muscles' passive pull (the default since passive round M1), so that
    // the comparison stays of the joint's geometry.
    let real = elbow(&ElbowOptions::cadaver(), true)?;
    let c = real.coordinates;
    let mut largest: f64 = 0.0;
    let mut beyond: Vec<(String, f64, f64)> = Vec::new();
    for angle in [20.0, 40.0, 60.0, 80.0, 100.0, 120.0] {
        // The moment arm of the real elbow is taken along its own path:
        // minus the change of the muscle's length per radian of flexion
        // with the other five coordinates settled at each angle.
        let poses = sweep(&real, &Loads::default(), &[angle - 1.0, angle + 1.0])?;
        let q = common::pose(&hinged, &[("elbow_flexion", angle)])?;
        for muscle in real.arm.model.muscles() {
            let lengths = [
                path_length(&real.arm, &muscle.name, &poses[0])?,
                path_length(&real.arm, &muscle.name, &poses[1])?,
            ];
            let turned = poses[1][c.flexion] - poses[0][c.flexion];
            let along_path = -(lengths[1] - lengths[0]) / turned;
            let hinge = moment_arm(&hinged, &muscle.name, "elbow_flexion", &q)?;
            largest = largest.max((along_path - hinge).abs());
            if (along_path - hinge).abs() >= 2e-3 {
                beyond.push((muscle.name.clone(), angle, along_path - hinge));
            }
        }
    }
    // Every muscle agrees to 2 mm at every angle but four, at 120° only:
    // the wrist and finger flexors that arise from the medial epicondyle,
    // whose flexion moment arms are 2.5 to 3.1 mm smaller on the real elbow
    // there. Their origins lie 28 to 34 mm along the hinge axis from the
    // elbow's centre (31 to 36 mm from the centre in a straight line), where
    // the 2.7° between the fitted axis and the hinge axis puts the two axes
    // 1.7 to 2.0 mm apart,
    // and their paths run straight from origin to forearm with no surface
    // at the elbow to fix their leverage. The test holds them to what was
    // found, so that a change either way is noticed.
    for (name, angle, difference) in &beyond {
        println!(
            "{name} at {angle}°: {:.2} mm from the hinged arm",
            1e3 * difference
        );
        // Carpus round 2 (the hand seated and hung from the proximal row,
        // which moves the load the forearm's loose coordinates settle
        // under): the long and medial heads of triceps at 20°, 2.51 and
        // 2.09 mm.
        let triceps_near_extension =
            name.starts_with("triceps") && *angle == 20.0 && (2e-3..2.7e-3).contains(difference);
        // Joint round 13 (the ulna shortened 1.70 mm, which moves the
        // forearm's loose coordinates' settling a little): brachialis at
        // 20°, 2.01 mm (1.97 before).
        let brachialis_near_extension =
            name == "brachialis" && *angle == 20.0 && (2e-3..2.1e-3).contains(difference);
        assert!(
            triceps_near_extension
                || brachialis_near_extension
                || (*angle == 120.0 && (-3.5e-3..-2e-3).contains(difference)),
            "{name} at {angle}°: {difference} m from the hinged arm"
        );
    }
    let names: Vec<&str> = beyond.iter().map(|(name, _, _)| name.as_str()).collect();
    assert_eq!(
        names,
        // Joint round 15 (the ulna shortened and its head seated, the hand
        // re-seated): brachialis and the long and medial heads of triceps at
        // 20° now agree to 2 mm.
        // Own-mesh stage 4b (a comparison of the model with itself,
        // re-pinned in quotes lane Q2, 2026-11-30): pronator teres arises at
        // `frangiamore2018`'s centre on the medial epicondyle, with the
        // other flexors from there, and so joins them at 120°: 2.12 mm
        // smaller on the real elbow.
        [
            "pronator_teres",
            "flexor_carpi_radialis",
            "flexor_carpi_ulnaris",
            "palmaris_longus",
            "flexor_digitorum_superficialis"
        ]
    );
    // The fitted axis of the joint surfaces lies 0.45 mm and 2.7° from the
    // hinge axis and the joint has a quarter of a millimetre of play, so
    // agreement to 2 mm is what the geometry allows.
    println!(
        "largest difference between a flexion moment arm of the real elbow and of the hinged arm: {:.2} mm",
        1e3 * largest
    );
    Ok(())
}

const LOAD: f64 = 2.0;

/// What a curl of the 2 kg weight from 20° to 110° did.
struct Curl {
    largest_error: f64,
    final_angle: f64,
    work: f64,
    lost: f64,
    heat: f64,
    gained: f64,
    steps: usize,
    seconds: f64,
}

fn tracking() -> Tracking {
    Tracking::critically_damped(20.0, 0.02)
}

fn tolerance() -> Tolerance {
    Tolerance {
        absolute: 1e-8,
        relative: 1e-8,
    }
}

/// The curl of `atlas_lift.rs` on the hinged arm with rigid tendons.
fn hinged_curl() -> Result<Curl, Box<dyn Error>> {
    let (arm, _) = definitions()?;
    let (held, grip) = held_weight(arm.holding(&HELD))?;
    let arm = Arm::assemble(held, Tendon::Rigid)?;
    let dof = arm.coordinates.len();
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let grasp = arm.coordinate(GRASP).unwrap_or(0);
    let steer = |target: Target, t: f64| steered(&grip, target, grasp, t);
    let (from, to) = (
        reference_with(&arm, &[("elbow_flexion", 20.0)])?,
        reference_with(&arm, &[("elbow_flexion", 110.0)])?,
    );
    let model = arm.model.with_damping(DVector::from_element(dof, 0.2))?;
    let (duration, hold) = (1.0, 0.5);
    let resting = vec![0.02; model.muscles().len()];
    let guess = model.pack(&from, &DVector::zeros(dof), &resting, &[])?;
    let still = Target::hold(from.clone());
    let holding = model
        .track_ahead(&guess, &still, &still, tracking())?
        .wanted_activations;
    let start = model.pack(&from, &DVector::zeros(dof), &holding, &[])?;
    let n = start.len();
    let mut augmented = DVector::zeros(n + 2);
    augmented.rows_mut(0, n).copy_from(&start);
    // Each pose's muscle paths are found once, for both calls and for the
    // Jacobian's columns that leave the pose unchanged.
    let mut paths = PathMemo::new(&model);
    let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let state = y.rows(0, n).into_owned();
        let target = steer(Target::minimum_jerk(&from, &to, duration, t), t);
        let horizon = t + tracking().activation_horizon;
        let ahead = steer(Target::minimum_jerk(&from, &to, duration, horizon), horizon);
        let command = paths.track_ahead(&state, &target, &ahead, tracking())?;
        let evaluation = paths.evaluate(&state, &command.excitations)?;
        let mut dy = DVector::zeros(n + 2);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.active_power;
        dy[n + 1] = evaluation.damping_power;
        Ok(dy)
    };
    let mut largest_error: f64 = 0.0;
    let mut observe = |t: f64, y: &DVector<f64>| {
        let target = Target::minimum_jerk(&from, &to, duration, t);
        largest_error = largest_error.max((y[elbow] - target.q[elbow]).abs());
    };
    let started = std::time::Instant::now();
    let (end, report) = tr_bdf2(
        &mut derivative,
        0.0,
        duration + hold,
        &augmented,
        tolerance(),
        &mut observe,
    )?;
    let gained =
        model.energy(&end.rows(0, n).into_owned())?.total() - model.energy(&start)?.total();
    Ok(Curl {
        largest_error,
        final_angle: end[elbow],
        work: end[n],
        lost: end[n + 1],
        heat: 0.0,
        gained,
        steps: report.accepted_steps,
        seconds: started.elapsed().as_secs_f64(),
    })
}

/// Where the humero-ulnar cartilage is pressed deepest in pose `q`, and
/// along which line the joint force acts (joint round J21): the deepest
/// patch point's place on the notch (position along the trochlear axis and
/// angle about it from the notch's zero direction, both in the ulna's own
/// frame), the share of the notch's arc that bears, and the force on the
/// ulna as an angle about the same axis. A force near an end of the arc
/// presses the notch's edge (edge loading); one near its middle spreads.
fn humeroulnar_contact_map(elbow: &RealElbow, q: &DVector<f64>) -> Result<(), Box<dyn Error>> {
    let pair = &elbow.humeroulnar;
    let definition = &elbow.definition.humeroulnar;
    let kinematics = elbow.arm.model.skeleton().kinematics(q)?;
    let (surface_rotation, surface_origin) = (
        *kinematics.rotation(pair.surface_link)?,
        *kinematics.origin(pair.surface_link)?,
    );
    let (patch_rotation, patch_origin) = (
        *kinematics.rotation(pair.patch_link)?,
        *kinematics.origin(pair.patch_link)?,
    );
    let axis = Vector3::from(definition.axis).normalize();
    let zero = Vector3::from(definition.zero_direction).normalize();
    let side = axis.cross(&zero);
    let [along, around] = definition.notch_grid;
    let thickness = definition.cartilage.thickness;
    let to_degrees = |angle: f64| angle.to_degrees();
    let angle_step = (definition.notch_angles[1] - definition.notch_angles[0]) / around as f64;
    let s_step = (definition.notch_along[1] - definition.notch_along[0]) / along as f64;
    // Each point's overlap and the combined thickness under it: the pair's
    // own where its cartilage varies (the seated elbow's map), else the
    // definition's one thickness.
    let mut depths = vec![0.0; along * around];
    let mut layer = vec![thickness; along * around];
    for (index, point) in pair.points.iter().enumerate() {
        if point.area == 0.0 {
            continue;
        }
        let world = patch_origin + patch_rotation * point.position;
        let local = surface_rotation.transpose() * (world - surface_origin);
        depths[index] = (-pair.surface.gap(&local).0).max(0.0);
        if let Some(layers) = &pair.layers {
            layer[index] = layers.patch[index] + layers.surface.at(&local).0;
        }
    }
    let shares: Vec<f64> = depths.iter().zip(&layer).map(|(d, h)| d / h).collect();
    let (deepest, share) = shares
        .iter()
        .copied()
        .enumerate()
        .fold(
            (0, 0.0),
            |best, (index, d)| if d > best.1 { (index, d) } else { best },
        );
    let (depth, thickness) = (depths[deepest], layer[deepest]);
    let (i, j) = (deepest / around, deepest % around);
    let state = elbow.state(q)?;
    let contact = state.humeroulnar;
    // The force on the ulna, in the ulna's frame (whose reference pose is
    // the definition's), as an angle about the trochlear axis.
    let on_ulna = patch_rotation.transpose() * (-contact.force_on_surface);
    let force_angle = on_ulna.dot(&side).atan2(on_ulna.dot(&zero));
    let bearing: Vec<usize> = (0..around)
        .filter(|&column| (0..along).any(|row| depths[row * around + column] > 0.0))
        .collect();
    println!(
        "J21 humero-ulnar map at {:.1}° of flexion: deepest {:.3} mm = {:.1} % of {:.2} mm at point ({i}, {j}) of {along} × {around}, {:.2} mm along the axis, {:.1}° about it (the notch spans {:.1}° to {:.1}°); {} points bear over {:.0} mm², peak pressure {:.2} MPa, force {:.0} N; the arc bears from column {} to {} ({:.1}° to {:.1}°); the force on the ulna points {:.1}° about the axis and {:.1}° out of the plane square to it",
        q[elbow.coordinates.flexion].to_degrees(),
        1e3 * depth,
        100.0 * share,
        1e3 * thickness,
        1e3 * (definition.notch_along[0] + (i as f64 + 0.5) * s_step),
        to_degrees(definition.notch_angles[0] + (j as f64 + 0.5) * angle_step),
        to_degrees(definition.notch_angles[0]),
        to_degrees(definition.notch_angles[1]),
        depths.iter().filter(|&&d| d > 0.0).count(),
        1e6 * contact.area,
        1e-6 * contact.peak_pressure,
        contact.force_on_surface.norm(),
        bearing.first().copied().unwrap_or(0),
        bearing.last().copied().unwrap_or(0),
        to_degrees(definition.notch_angles[0] + bearing.first().copied().unwrap_or(0) as f64 * angle_step),
        to_degrees(definition.notch_angles[0] + (bearing.last().copied().unwrap_or(0) + 1) as f64 * angle_step),
        to_degrees(force_angle),
        to_degrees((on_ulna.dot(&axis) / on_ulna.norm()).asin()),
    );
    // Overlap as tenths of the thickness under it, rows along the axis (medial
    // first), columns about it.
    for row in 0..along {
        let line: String = (0..around)
            .map(|column| {
                let share = shares[row * around + column];
                if share <= 0.0 {
                    '.'
                } else {
                    char::from_digit(((10.0 * share) as u32).min(9), 10).unwrap_or('#')
                }
            })
            .collect();
        println!("J21 {row:2} {line}");
    }
    Ok(())
}

#[test]
fn the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up() -> TestResult {
    let hinged = hinged_curl()?;

    let (arm, definition) = definitions()?;
    let (held, grip) = held_weight(arm.holding(&HELD))?;
    let mut elbow = RealElbow::assemble(
        held,
        definition,
        Tendon::Rigid,
        &grouped(&ElbowOptions::default()),
    )?;
    let c = elbow.coordinates;
    let coordinates = elbow.arm.coordinates.len();
    // The coordinates the muscles are asked to control: the elbow's bend
    // and, with the weight in the grasp (the default since grasp round 2),
    // the grasp, held closed on the handle.
    let grasp = elbow.arm.coordinate(GRASP);
    let tracked: Vec<usize> = std::iter::once(c.flexion).chain(grasp).collect();
    let closed = grasp.map(|index| elbow.arm.coordinates[index].reference);
    // The same joint damping as the hinged curl, on the flexion coordinate
    // (and on the grasp).
    let mut damping = DVector::zeros(coordinates);
    damping[c.flexion] = 0.2;
    if let Some(index) = grasp {
        damping[index] = 0.2;
    }
    elbow.arm.model = elbow.arm.model.clone().with_damping(damping)?;
    let model = &elbow.arm.model;
    let count = model.muscles().len();
    let tracked_at = |degrees: f64| {
        DVector::from_iterator(
            tracked.len(),
            std::iter::once(degrees.to_radians()).chain(closed),
        )
    };
    let (from, to) = (tracked_at(20.0), tracked_at(110.0));
    let (duration, hold) = (1.0, 0.5);

    // Start at rest holding the weight: the pose in which the joint
    // balances under the muscle tensions that hold the weight, found by
    // repeating "settle the joint, ask the controller" a few times.
    let rest = DVector::zeros(coordinates);
    let mut q = at_flexion(&elbow, 20.0);
    let mut activations = vec![0.02; count];
    for _ in 0..5 {
        let state = model.pack(&q, &rest, &activations, &[])?;
        let tensions = model
            .evaluate(&state, &activations)?
            .muscles
            .iter()
            .map(|muscle| muscle.state.tendon_force)
            .collect();
        let loads = Loads {
            muscle_tensions: tensions,
            ..Loads::default()
        };
        q = elbow.settle(&q, &c.loose(), &loads)?.q;
        let state = model.pack(&q, &rest, &activations, &[])?;
        let still = Target::hold(from.clone());
        activations = model
            .track_coordinates_ahead(&state, &tracked, &still, &still, tracking())?
            .wanted_activations;
    }
    let start = model.pack(&q, &rest, &activations, &[])?;

    let n = start.len();
    let mut augmented = DVector::zeros(n + 3);
    augmented.rows_mut(0, n).copy_from(&start);
    let mut largest_shortfall: f64 = 0.0;
    // Each pose's muscle paths are found once, for both calls and for the
    // Jacobian's columns that leave the pose unchanged.
    let mut paths = PathMemo::new(model);
    let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let state = y.rows(0, n).into_owned();
        // The grasp, second of the tracked coordinates, follows the
        // planned squeeze (grasp round 3).
        let target = steered(&grip, Target::minimum_jerk(&from, &to, duration, t), 1, t);
        let horizon = t + tracking().activation_horizon;
        let ahead = steered(
            &grip,
            Target::minimum_jerk(&from, &to, duration, horizon),
            1,
            horizon,
        );
        let command =
            paths.track_coordinates_ahead(&state, &tracked, &target, &ahead, tracking())?;
        largest_shortfall = largest_shortfall.max(command.shortfall.amax());
        let evaluation = paths.evaluate(&state, &command.excitations)?;
        let mut dy = DVector::zeros(n + 3);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.active_power;
        dy[n + 1] = evaluation.damping_power;
        dy[n + 2] = evaluation.element_dissipation;
        Ok(dy)
    };
    // What the joint is doing at every accepted step.
    let thickness = [
        elbow.definition.humeroulnar.cartilage.thickness,
        elbow.definition.humeroradial.cartilage.thickness,
    ];
    let mut largest_error: f64 = 0.0;
    let (mut deepest, mut slide, mut turn): (f64, f64, f64) = (0.0, 0.0, 0.0);
    let (mut peak_force, mut peak_angle, mut peak_parts) = (0.0, 0.0, (0.0, 0.0));
    let mut last_force = 0.0;
    let mut failed = None;
    // The poses of the deepest overlap and of the peak force (joint round
    // J21's map of the contact).
    let (mut deepest_q, mut peak_q) = (DVector::zeros(coordinates), DVector::zeros(coordinates));
    // The largest cartilage pressure over the curl, for comparison with
    // `kahmann2023`'s film (joint round J22).
    let mut peak_pressure = 0.0_f64;
    let mut observe = |t: f64, y: &DVector<f64>| {
        let target = Target::minimum_jerk(&from, &to, duration, t);
        largest_error = largest_error.max((y[c.flexion] - target.q[0]).abs());
        let q = y.rows(0, coordinates).into_owned();
        match elbow.state(&q) {
            Ok(state) => {
                let ulnar = state.humeroulnar;
                let radial = state.humeroradial.map_or(ulnar, |found| found);
                let here = (ulnar.peak_depth / thickness[0]).max(radial.peak_depth / thickness[1]);
                peak_pressure = peak_pressure
                    .max(ulnar.peak_pressure)
                    .max(radial.peak_pressure);
                if here > deepest {
                    deepest = here;
                    deepest_q.copy_from(&q);
                }
                last_force = state.joint_force().norm();
                if last_force > peak_force {
                    peak_force = last_force;
                    peak_q.copy_from(&q);
                    peak_angle = q[c.flexion];
                    peak_parts = (
                        ulnar.force_on_surface.norm(),
                        radial.force_on_surface.norm(),
                    );
                }
            }
            Err(error) => failed = Some(error.to_string()),
        }
        for index in c.slides {
            slide = slide.max(q[index].abs());
        }
        turn = turn.max(q[c.valgus].abs()).max(q[c.axial].abs());
    };
    let started = std::time::Instant::now();
    let (end, report) = tr_bdf2(
        &mut derivative,
        0.0,
        duration + hold,
        &augmented,
        tolerance(),
        &mut observe,
    )?;
    if let Some(error) = failed {
        return Err(error.into());
    }
    let before = model.energy(&start)?;
    let after = model.energy(&end.rows(0, n).into_owned())?;
    let real = Curl {
        largest_error,
        final_angle: end[c.flexion],
        work: end[n],
        lost: end[n + 1],
        heat: end[n + 2],
        gained: after.total() - before.total(),
        steps: report.accepted_steps,
        seconds: started.elapsed().as_secs_f64(),
    };
    for (label, curl) in [("hinged arm", &hinged), ("real elbow", &real)] {
        println!(
            "{label}: largest tracking error {:.3}°, ends at {:.2}°, fibre work {:.3} J, joint damping loss {:.4} J, heat in ligaments and cartilage {:.5} J, energy gained {:.3} J; {} steps in {:.1} s",
            curl.largest_error.to_degrees(),
            curl.final_angle.to_degrees(),
            curl.work,
            curl.lost,
            curl.heat,
            curl.gained,
            curl.steps,
            curl.seconds
        );
    }
    let weight = LOAD * 9.80665;
    let (measured, _) = published("joint_force_weight_in_hand")?;
    let (per_load, _) = published("joint_force_per_hand_load")?;
    // The model's contact energy holds the handle's as well when the weight
    // is in the grasp (11.7 mJ for the 25 N squeeze at 27 N/mm since grasp
    // round 3; 2.9 mJ for 34 N at 200 N/mm before): the cartilage's is the
    // rest.
    let handle_energy = match grasp {
        Some(_) => {
            let q = end.rows(0, coordinates).into_owned();
            let kinematics = model.skeleton().kinematics(&q)?;
            HandleContact::of(&elbow.arm)?.energy(&biomech::joint::SkeletonState {
                skeleton: model.skeleton(),
                q: &q,
                kinematics: &kinematics,
                motion: None,
            })?
        }
        None => 0.0,
    };
    let cartilage = after.contact - handle_energy;
    humeroulnar_contact_map(&elbow, &deepest_q)?;
    humeroulnar_contact_map(&elbow, &peak_q)?;
    // For information, not asserted: the film's peaks are extrapolated about
    // seven-fold past its calibration (R51a) and were taken at 1000 N along
    // a potted forearm, not in a curl.
    println!(
        "real elbow: peak cartilage pressure over the curl {:.2} MPa ({:?}; overlap bound {:.2}); kahmann2023's film read 10.1 ± 3.3 MPa at 1000 N along the forearm (8 elbows, 4 donors, 1 F / 3 M; film calibrated to about 1.4 MPa, so extrapolated)",
        1e-6 * peak_pressure,
        elbow.definition.humeroulnar.cartilage.law(),
        overlap_bound(&elbow.definition.humeroulnar.cartilage)
    );
    println!(
        "real elbow: elastic energy at the end {:.5} J in ligaments, {:.5} J in cartilage ({handle_energy:.5} J more in the handle); deepest overlap {:.1} % of the cartilage; slides up to {:.2} mm, valgus and axial turns up to {:.1}°",
        after.ligament,
        cartilage,
        100.0 * deepest,
        1e3 * slide,
        turn.to_degrees()
    );
    println!(
        "joint force on the humerus: peak {peak_force:.0} N at {:.0}° of flexion ({:.0} N humero-ulnar, {:.0} N humero-radial), {last_force:.0} N holding at the end: {:.1} and {:.1} times the weight in the hand. Published models: {measured:.0} N for a 2.3 kg weight, {:.1} times it (King 2019 as quoted by Meijering 2023); {:.1} times the weight at its peak near 10° (Varadarajan & Kincaid 2019)",
        peak_angle.to_degrees(),
        peak_parts.0,
        peak_parts.1,
        peak_force / weight,
        last_force / weight,
        measured / (2.3 * 9.80665),
        per_load / 100.0
    );

    // The numbers the chapter "Stage 4: the real elbow" quotes of the two
    // curls, each to the digits quoted; since modelling rounds M-A (the
    // arm's muscles) and M-B (kahmann2023's cartilage, 6 MPa and Poisson's
    // ratio 0.4, in the foundation), measured together; the chapter is to
    // follow, and the values before both rounds are in the comments.
    let quoted = [
        (
            "hinged arm: largest departure from the wanted bend, °",
            hinged.largest_error.to_degrees(),
            0.018, // 0.017 before tissue round 14; 0.014
            3,
        ),
        (
            "real elbow: largest departure from the wanted bend, °",
            real.largest_error.to_degrees(),
            0.023, // 0.021 before tissue round 14
            3,
        ),
        (
            "hinged arm: bend at the end, °",
            hinged.final_angle.to_degrees(),
            110.0,
            2,
        ),
        (
            "real elbow: bend at the end, °",
            real.final_angle.to_degrees(),
            110.0,
            2,
        ),
        ("hinged arm: fibre work, J", hinged.work, 8.762, 3), // 8.953 before the cleanup pass of 2026-11-19; 8.667 before tissue round 14; 9.507; 8.579 before P17
        ("real elbow: fibre work, J", real.work, 8.867, 3), // 9.053 before the cleanup pass; 8.770 before tissue round 14; 9.593; 8.693 before P17
        ("hinged arm: time steps", hinged.steps as f64, 715.0, 0), // 727 before the cleanup pass; 723 before shoulder round 3; 714 before tissue round 14; 725; 715
        ("real elbow: time steps", real.steps as f64, 1988.0, 0), // 2003 before the cleanup pass; 2020 before shoulder round 3; 2012 as grasp round 2 measured it, 2020 on the merged tree (book catch-up pass); 1753 before tissue round 14; 2410; 1735
        ("largest slide, mm", 1e3 * slide, 1.15, 2), // 1.19 before tissue round 14; 1.00; 1.17
        ("largest tip or twist, °", turn.to_degrees(), 2.5, 1), // 1.8 before tissue round 14; 2.6
        (
            "deepest overlap, % of the cartilage",
            100.0 * deepest,
            16.6, // 16.7 before the cleanup pass and with joint round 6's cartilage; 17.4 before tissue round 14; 9.9; 16.8 before P17
            1,
        ),
        ("peak joint force, N", peak_force, 472.0, 0), // 488 before the cleanup pass; 408 before tissue round 14; 356; 405
        ("bend at the peak, °", peak_angle.to_degrees(), 33.0, 0), // 31 before the cleanup pass; 26 before tissue round 14; 25
        ("ulna on humerus at the peak, N", peak_parts.0, 399.0, 0), // 411 before the cleanup pass; 303 before tissue round 14; 282; 301
        ("radius on humerus at the peak, N", peak_parts.1, 80.0, 0), // 86 before the cleanup pass; 110 before tissue round 14; 78; 109
        ("joint force holding at the end, N", last_force, 283.0, 0), // 269 before the cleanup pass; 225 before tissue round 14; 213; 218
        ("peak over the weight", peak_force / weight, 24.1, 1), // 24.9 before the cleanup pass; 20.8 before tissue round 14; 18.1; 20.7
        ("holding over the weight", last_force / weight, 14.4, 1), // 13.7 before the cleanup pass; 11.5 before tissue round 14; 10.8; 11.1
        ("damping loss, J", real.lost, 0.705, 3),
        ("heat in ligaments and cartilage, J", real.heat, 0.004, 3), // 0.001; 0.003
        ("left over, J", real.work - real.lost - real.heat, 8.158, 3), // 8.344 before the cleanup pass; 8.062 before tissue round 14; 8.887; 7.985
        ("energy gained, J", real.gained, 8.158, 3), // 8.344 before the cleanup pass; 8.062 before tissue round 14; 8.887; 7.985
        ("stored in the ligaments, mJ", 1e3 * after.ligament, 2.7, 1), // 2.5 before the cleanup pass; 2.7 before tissue round 14; 3.9
        ("stored in the cartilage, mJ", 1e3 * cartilage, 29.6, 1), // 28.6 before the cleanup pass; 24.7 before tissue round 14; 9.3; 23.4
    ];
    // Since grasp round 2 the weight is held in the grasp's handle by
    // friction (the values above are the welded hand's, `KENOMA_HAND=welded`):
    // the finger flexors hold the fingers closed on it, and the humeral head
    // of FDS pulls across the elbow with them. The joint carries more.
    // Since grasp round 3 the squeeze follows the load (R19b's grip law, μ
    // 0.45, 27 N/mm); grasp round 2's constant squeeze gave the values in
    // the comments (`KENOMA_GRIP=constant` now gives that squeeze on the new
    // handle, not those values).
    // Re-measured after carpus round 2 seated the hand and hung it from the
    // proximal row, with grasp round 3's grip law and shoulder round 3's
    // shares (before carpus round 2: 0.019, 0.024, 8.939 and 9.023 J, 897
    // and 2094 steps, 1.14 mm, 2.5°,
    // 21.0 %, 532 N at 31°, 477 and 73 N, 269 N, 27.1, 13.7, 0.705 and
    // 0.004 J, 8.313 J, 2.5 and 28.9 mJ).
    // Re-measured in the cleanup pass of 2026-11-19 (the muscle refit's
    // specific tension and activation rules, the deactivation time of
    // 0.075 s, the tissue's measured sizes): before it, 0.025°, 9.050 and
    // 9.130 J, 902 and 2153 steps, 1.13 mm, 2.6°, 21.5 %, 541 N at 30°, 487
    // and 72 N, 269 N, 27.6, 13.7, 0.005 J, 8.420 J, 2.7 and 27.5 mJ.
    // Carpus round 3 (brachioradialis and pronator teres at their measured
    // attachment distances): before it 0.018° and 0.024°, 8.754 and 8.843 J,
    // 896 and 2087 steps, 1.14 mm, 2.6°, 19.8 %, 516 N at 32°, 463 and 68 N,
    // 284 N, 26.3, 14.5, 8.133 J, 2.7 and 29.5 mJ.
    // Joint round 13 (the atlas ulna shortened 1.70 mm towards the measured
    // ulnar variance, its muscles carried with it): before it 8.612 J, 890
    // and 2008 steps, 60 N on the radius at the peak.
    // Joint round 15 (the ulna shortened 3.85 mm, to the measured mean
    // variance, and the carpus and hand re-seated with it): before it 8.611
    // and 8.697 J, 1988 steps, 1.16 mm, 2.4°, 492 N, 61 N on the radius,
    // 263 N, 13.4, 7.988 J and 28.2 mJ. Joint round 15's weighted fit (the
    // ulnar head seated in the notch, 3.86 mm): before it 8.603 and 8.691 J,
    // 884 and 1970 steps, 1.17 mm, 2.3°, 19.9 %, 493, 446 and 62 N, 264 N,
    // 25.1, 13.5, 7.981 J, 2.4 and 28.6 mJ.
    // Joint round 16 (the olecranon's beak extended 3.56 mm, the ulna's seat
    // re-fitted to 3.91 mm, 2.34 and 0.81 mm): before it 8.637 and 8.723 J,
    // 2018 steps, 1.16 mm, 2.4°, 263 N, 13.4, 8.014 J and 28.0 mJ (quotes of
    // the model, re-pinned). Merged with the forearm share round (the
    // forearm muscles at their measured shares) and tissue round 19: before
    // it 8.644 and 8.730 J, 881 and 2004 steps, 1.17 mm, 19.6 %, 490, 443,
    // 61, 264 N, 25.0, 13.5, 8.020 J, 2.5 and 28.3 mJ.
    // Re-pinned in joint round 18 (the model's own values), after R26a's
    // fibre lengths (the hinged arm too) and the anterior capsule in the
    // default elbow: before, 8.582 and 8.676 J, 889 and 2146 steps, 1.16 mm,
    // 17.2 %, 476, 419, 68 N, 24.3, 7.967 J, 2.6 and 26.9 mJ.
    // Re-pinned again in the book pass 2026-11-28 after R26b's pronator
    // teres (6.0 cm): before it 8.555 and 8.650 J, 887 and 2039 steps,
    // 17.7 %, 473, 421, 64 N, 24.1, 7.941 J, 2.5 and 27.4 mJ.
    // Re-pinned by integration lane I1 (2026-11-28) after carpus round 4
    // held ECU in its groove on the ulnar head (e4ee4249; the model's own
    // values): before it 8.593 and 8.684 J, 884 and 2074 steps, 1.17 mm,
    // 471, 417, 65 N, 24.0, 7.975 J and 27.2 mJ.
    // Re-pinned in passive round M1 (2026-11-28; the model's own values):
    // persad2021's passive curve for every line muscle, the measured
    // operating lengths of triceps, biceps and brachioradialis, the
    // deactivation time re-fitted to 0.063 s. Before it (integration lane
    // I1's values): 0.019° and 0.025°, 8.595 and 8.686 J, 883 and 2097
    // steps, 1.16 mm, 2.3°, 17.4 %, 472 N at 31°, 418 and 66 N, 262 N, 24.1,
    // 13.3, 0.705 and 0.004 J, 7.977 J, 2.6 and 27.1 mJ. The fibres do 2.2 J
    // more work because the relaxed muscles store and return far less
    // passive energy on the softer curve, and the joint carries less (the
    // antagonists' passive pull is smaller).
    // Re-pinned in carpus round 7 (2026-11-29; the model's own values): the
    // pisiform turned by its measured coupling and re-seated on the Brown
    // carpal database's relations, which moves flexor carpi ulnaris's
    // operating length and so its tendon (226.8 to 222.3 mm), a muscle that
    // crosses the elbow. Before it, and after hand H2j's grasp fix below: 896
    // and 2200 steps (894 and 2224 with both).
    // Re-pinned in hand round H2k (2026-11-29; the model's own values): the
    // thumb ray seated on the trapezium, which moves the four long thumb
    // tendons' insertions and so their slack lengths and the grasp's wrist
    // balance; every other number here is unchanged to its quoted digits,
    // and the adaptive steps went 894 and 2224 to 896 and 2238.
    // Re-pinned in hand round H2p (2026-11-30; the model's own values): H1's
    // lumped interossei on H2's rule (6.71 -> 9.20 cm2, 25 -> 32.0 mm), so
    // they take more of the grasp's closing moment and FDS and FDP, which
    // cross the wrist (and FDS the elbow), less. Before it: 10.901 J, 896
    // and 2238 steps, 22.8 %, 407, 383 and 37 N, 20.7, 10.191 and 10.191 J,
    // 2.4 and 16.2 mJ.
    // Re-pinned in elbow ligament round LG1 (2026-11-29; the model's own
    // values): the anterior bundle at reynolds2024's derived 42.7 N/mm in
    // place of 72.3 N/mm, its origin disc at the pooled 25.0 mm². Before it:
    // 2238 steps, 170 N and 8.7 times the weight holding at the end, 2.4 and
    // 16.2 mJ stored in the ligaments and the cartilage; every other number
    // here is unchanged to its quoted digits.
    // Both merged (hand round H2p after LG1; the model's own values,
    // re-pinned): 2205 steps, 169 N and 8.6 times holding, 2.1 and 15.8 mJ;
    // the rest as H2p alone.
    // Hand round H2r (the long finger flexors' measured wrist levers, their
    // operating length at maximal effort and H1's PIP and DIP excursion; FDS
    // crosses the elbow; the model's own values, re-pinned): 10.901 J, 895
    // and 2191 steps, overlap 22.7 %, peak 406 N (ulna 383 N), 20.7 times,
    // 10.191 J; before it 10.902 J, 897 and 2205 steps, 22.3 %, 404 (381)
    // N, 20.6 times and 10.192 J.
    // Hand round H2s (the lumped interossei on their measured 2.57 mm lever,
    // so FDS and FDP, which cross the wrist and FDS the elbow, carry more of
    // the grasp; the model's own values, re-pinned): 10.899 J, 896 and 2202
    // steps, overlap 24.1 %, peak 412 N (ulna 389, radius 38 N), 21.0 times,
    // heat 0.005 J, 10.189 J, 16.2 mJ in the cartilage; before it 10.901 J,
    // 895 and 2191 steps, 22.7 %, 406 (383, 36) N, 20.7 times, 0.004 J,
    // 10.191 J and 15.8 mJ.
    // Own-mesh stage 4b (the measured elbow attachments: the forearm
    // extensors' origins on `bernholt2020`'s footprints, pronator teres's at
    // `frangiamore2018`'s centre, triceps long and lateral 19.9 mm from the
    // olecranon's tip, the biceps 34 mm below the radial head; the model's
    // own values, re-pinned in quotes lane Q2, 2026-11-30): 0.023° and
    // 0.020°, 10.856 and 10.913 J, 884 and 2007 steps, 1.14 mm, 2.4°,
    // overlap 26.2 %, peak 434 N (ulna 411, radius 41 N) at 37°, 22.1 times,
    // 10.202 J, 2.2 and 18.1 mJ; before it 0.022° and 0.019°, 10.835 and
    // 10.899 J, 896 and 2202 steps, 1.13 mm, 2.3°, 24.1 %, 412 (389, 38) N,
    // 21.0 times, 10.189 J, 2.1 and 16.2 mJ. The extensors that now extend
    // the elbow at 90° and the triceps's larger lever are antagonists the
    // flexors pull against, so the joint carries more at the peak.
    // Elbow round E2 (ECRB's line from the proximal point of its measured
    // footprint, so it bends the elbow at every angle; the model's own
    // values, re-pinned, 2026-11-30): before it 10.856 and 10.913 J, 884
    // and 2007 steps, overlap 26.2 %, 169 N holding, 10.202 J and 18.1 mJ.
    // The overlap, 25.9 %, is still past `DEEPEST` (below).
    // Elbow round E4 (the triceps wrapping the olecranon on the ulna, its
    // lever falling with flexion; the model's own values, re-pinned,
    // 2026-11-30): before it 0.019°, 10.848 and 10.904 J, 1959 steps on the
    // real elbow, overlap 25.9 %, peak 434 N (ulna 411, radius 41) at 22.1
    // times the weight, 168 N holding (8.6 times), 10.194 J and 18.2 mJ.
    // The overlap, 26.0 %, is still past
    // `DEEPEST`.
    // Tissue round 24 (the controller reckons the fibres at the target's
    // speed by default, leaving their damping on the error; the model's own
    // values, re-pinned, 2026-12-01): before it 0.023° and 0.020°, 881 and
    // 1980 steps; every other quote unchanged to its digits.
    const GRASPED: [(&str, f64); 24] = [
        (
            "hinged arm: largest departure from the wanted bend, °",
            0.022,
        ),
        (
            "real elbow: largest departure from the wanted bend, °",
            0.019,
        ),
        ("hinged arm: bend at the end, °", 110.0),
        ("real elbow: bend at the end, °", 110.0),
        ("hinged arm: fibre work, J", 10.854),
        ("real elbow: fibre work, J", 10.908),
        ("hinged arm: time steps", 886.0),
        // Hand H2j: 2,215 until the grasp's knuckle pulleys' turn windows
        // were centred on the tendons' own end points; every other number
        // here is unchanged to its quoted digits, so the 15 fewer adaptive
        // steps are rounding in the wrap's turn (re-pinned).
        ("real elbow: time steps", 1965.0),
        ("largest slide, mm", 1.14),
        ("largest tip or twist, °", 2.4),
        ("deepest overlap, % of the cartilage", 26.0),
        ("peak joint force, N", 438.0),
        ("bend at the peak, °", 37.0),
        ("ulna on humerus at the peak, N", 414.0),
        ("radius on humerus at the peak, N", 42.0),
        ("joint force holding at the end, N", 167.0),
        ("peak over the weight", 22.3),
        ("holding over the weight", 8.5),
        ("damping loss, J", 0.705),
        ("heat in ligaments and cartilage, J", 0.005),
        ("left over, J", 10.198),
        ("energy gained, J", 10.198),
        ("stored in the ligaments, mJ", 2.2),
        ("stored in the cartilage, mJ", 18.1),
    ];
    let grasped = grasp.is_some();
    let quoted = quoted.map(|(what, found, said, decimals)| {
        let said = match GRASPED.iter().find(|(label, _)| *label == what) {
            Some(&(_, value)) if grasped => value,
            _ => said,
        };
        (what, found, said, decimals)
    });
    let mut differ = Vec::new();
    for (what, found, said, decimals) in quoted {
        let finer = decimals + 2;
        println!("{what}: {found:.finer$} (quoted {said:.decimals$})");
        if format!("{found:.decimals$}") != format!("{said:.decimals$}") {
            differ.push(format!("{what}: {found} against {said}"));
        }
    }
    assert!(differ.is_empty(), "{}", differ.join("; "));

    // The curl succeeds as on the hinged arm.
    assert!(real.largest_error.to_degrees() < 2.0);
    assert!((real.final_angle - to[0]).abs().to_degrees() < 0.5);
    assert!(
        largest_shortfall < 1e-6,
        "the muscles fell {largest_shortfall} N·m short"
    );
    // Like the hinged arm: the same path within a tenth of a degree more
    // error, and the same fibre work within two per cent.
    assert!(
        (real.largest_error - hinged.largest_error)
            .abs()
            .to_degrees()
            < 0.1
    );
    assert!((real.work - hinged.work).abs() < 0.02 * hinged.work);
    // The joint stays together. `DEEPEST` is the contact law's chosen limit
    // of validity, not a regression pin, so it is not re-pinned: since
    // own-mesh stage 4b the peak joint force rose from 412 to 434 N and the
    // deepest overlap from 24.1 to 26.2 % of the cartilage, past it, and
    // this assertion fails (quotes lane Q2, 2026-11-30).
    // Joint round J21 traced it (the maps printed above): the deepest point
    // is the medial edge of the notch's coronoid half, where the forearm's
    // flexors in the grasp press the ulna onto the medial wall of the
    // trochlear groove (welded hand: 19.6 % at 379 N on the ulna); stage
    // 4b's biceps insertion, with less leverage early in the lift, adds 23 N
    // and 1.3 points. Under the large-strain law the share is set by the
    // peak pressure alone, 1 - exp(-p / S), so the quarter is a cap of
    // 3.70 MPa; a measured thickness (1.65 to 2.2 mm) moves it only from
    // 27.2 to 25.0 %. No measured fix was found; the failure stands.
    // Joint round J22 built R51a's strain-stiffening law (staged in
    // `elbow-spec.toml` [contact.stiffening], off) and its bound, 0.30. On
    // it this curl reaches 17.9 % at 5.75 MPa (B 6: 20.3 %, 5.09 MPa; B 12:
    // 16.1 %, 6.33 MPa) and passes; but the seated elbow's measured rigs
    // regress (`kahmann2023`'s radial share, `markolf1998`'s varus share),
    // so the law was not adopted and this failure stands on the large-strain
    // law's chosen quarter (`reports/joints-j22.md`).
    let bound = overlap_bound(&elbow.definition.humeroulnar.cartilage);
    assert!(
        deepest < bound,
        "deepest overlap {deepest} of the cartilage, past the contact law's limit {bound}"
    );
    assert!(slide < 2e-3 && turn < 8.0_f64.to_radians());
    // Energy: what the model gained is the work of its fibres less what
    // joint damping and the dashpots of ligaments and cartilage turned
    // into heat, with the elastic energy of ligaments and cartilage counted.
    assert!(after.gravitational - before.gravitational > 2.0);
    assert!(after.ligament > 0.0 && after.contact > 0.0 && real.heat > 0.0);
    assert!(
        (real.gained - (real.work - real.lost - real.heat)).abs() < 1e-4 * real.work,
        "gained {} J, fibre work {} J, damping loss {} J, heat {} J",
        real.gained,
        real.work,
        real.lost,
        real.heat
    );
    // The joint carries several times the weight in the hand, as the
    // published models find; they are models of other tasks, so no closer
    // comparison is asserted.
    assert!(peak_force > 3.0 * weight && peak_force < 30.0 * weight);
    Ok(())
}
