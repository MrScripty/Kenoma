//! Joint round 17: the distal radio-ulnar joint's cartilage contact
//! (`ForearmPaths::druj_contact`, `biomech_arm::druj_contact`) and the
//! olecranon's contact in its fossa (`ElbowOptions::olecranon_stop`,
//! `biomech_arm::olecranon_stop`); `reports/joint-round17.md`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::joint::contact::ContactPair;
use biomech::joint::SkeletonState;
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::forearm_paths::ForearmPaths;
use biomech_arm::real_elbow::{ElbowDefinition, ElbowOptions, RealElbow};
use common::TestResult;
use nalgebra::{DVector, Vector3};

const HELD: [&str; 5] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "wrist_flexion",
    "wrist_deviation",
];

fn model(paths: ForearmPaths, olecranon_stop: bool) -> Result<RealElbow, Box<dyn Error>> {
    let mut arm: ArmDefinition = common::variant::arm_definition()?;
    arm.gravity = [0.0; 3];
    let definition: ElbowDefinition = serde_json::from_str(ATLAS_SEATED_ELBOW_JSON)?;
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        definition,
        Tendon::Rigid,
        &ElbowOptions {
            forearm: Some(paths),
            olecranon_stop,
            // `JR17_GROUPS=capsule,...`: ligament groups for a survey.
            ligament_groups: std::env::var("JR17_GROUPS")
                .map(|text| {
                    text.split(',')
                        .filter(|g| !g.is_empty())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default(),
            ..ElbowOptions::cadaver()
        },
    )?)
}

/// The pressure-weighted centre of a contact's patch in the patch link's
/// frame (m), or `None` when nothing touches.
fn contact_centre(
    pair: &ContactPair,
    state: &SkeletonState<'_>,
) -> Result<Option<Vector3<f64>>, Box<dyn Error>> {
    let k = state.kinematics;
    let (rs, os) = (k.rotation(pair.surface_link)?, k.origin(pair.surface_link)?);
    let (rp, op) = (k.rotation(pair.patch_link)?, k.origin(pair.patch_link)?);
    let (mut sum, mut weight) = (Vector3::zeros(), 0.0);
    for point in &pair.points {
        let world = op + rp * point.position;
        let (gap, _) = pair.surface.gap(&(rs.transpose() * (world - os)));
        if gap < 0.0 && point.area > 0.0 {
            let (p, _) = pair.foundation.pressure(-gap);
            sum += point.position * (p * point.area);
            weight += p * point.area;
        }
    }
    Ok((weight > 0.0).then(|| sum / weight))
}

/// Where the ulnar head's seat axis stands on the notch along the notch's
/// dorsal direction (mm from the notch's middle, + dorsal) with the forearm
/// at `degrees`, unloaded, the elbow extended and every loose coordinate
/// free.
fn head_on_notch(elbow: &RealElbow, degrees: f64) -> Result<f64, Box<dyn Error>> {
    let pair = elbow.druj_contact.as_ref().ok_or("no DRUJ contact")?;
    let spring = elbow.druj.as_ref().ok_or("no DRUJ spring")?;
    let rotation = elbow
        .arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?;
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    q[rotation] = degrees.to_radians();
    let found = elbow.settle(&q, &elbow.coordinates.free(), &Default::default())?;
    let k = elbow.arm.model.skeleton().kinematics(&found.q)?;
    let biomech::joint::contact::ArticularSurface::Revolution(seat) = &pair.surface else {
        return Err("the seat is not a surface of revolution".into());
    };
    let area: f64 = pair.points.iter().map(|p| p.area).sum();
    let mid = pair
        .points
        .iter()
        .fold(Vector3::zeros(), |s, p| s + p.position * p.area)
        / area;
    let head = k.point(pair.surface_link, &seat.point)?;
    let middle = k.point(pair.patch_link, &mid)?;
    let dorsal = k.rotation(pair.patch_link)? * spring.dorsal_in_ulna;
    let axis = k.rotation(pair.surface_link)? * seat.axis;
    let offset = head - middle;
    let offset = offset - axis * offset.dot(&axis);
    Ok(1e3 * offset.dot(&dorsal))
}

/// Joint round 17: as the forearm pronates the ulnar head glides dorsally
/// in the sigmoid notch, like for like with `matsuki2010` (abstract; 10
/// forearms of 5 men, 3-D CT: the ulna translates 3.9 ± 1.5 mm dorsally
/// from supination to pronation), within two of its SDs. `li2026druj`
/// (2.2 mm, 38 living wrists) and `olerud1988` (1.3-2.2 mm, 10) read less;
/// the report compares them.
#[test]
fn the_ulnar_head_glides_dorsally_in_its_notch_as_the_forearm_pronates() -> TestResult {
    let elbow = model(ForearmPaths::PIVOTED_CONTACT, true)?;
    let supinated = head_on_notch(&elbow, -85.0)?;
    let pronated = head_on_notch(&elbow, 76.9)?;
    let travel = pronated - supinated;
    println!("the head on the notch: {supinated:+.2} mm in supination, {pronated:+.2} in pronation; dorsal travel {travel:.2} mm (matsuki2010 3.9 ± 1.5)");
    assert!((3.9 - 2.0 * 1.5..=3.9 + 2.0 * 1.5).contains(&travel));
    Ok(())
}

/// Joint round 17: the olecranon's tip meets its fossa a few degrees beyond
/// straight. The hinge is held at each flexion with every other loose
/// coordinate free; the stop first carries force within the measured
/// passive hyperextension of healthy elbows, the stop of the examiner's
/// push (`cdc-normal-rom`'s public dataset: 3.85 ± 4.85° beyond straight,
/// 674 people aged 2-69, supine goniometry), within two of its SDs, and
/// beyond the model's extension limit (`elbow_flexion`'s -0.8°). The
/// comparison is judged like for like: the measured end point is where the
/// examiner meets a hard end feel.
#[test]
fn the_olecranon_meets_its_fossa_a_few_degrees_beyond_straight() -> TestResult {
    let elbow = model(ForearmPaths::PIVOTED_CONTACT, true)?;
    let pair = elbow.olecranon.clone().ok_or("no olecranon stop")?;
    let flexion = elbow.coordinates.flexion;
    let free: Vec<usize> = elbow
        .coordinates
        .free()
        .into_iter()
        .filter(|&i| i != flexion)
        .collect();
    let skeleton = elbow.arm.model.skeleton();
    let mut meets = None;
    // Joint round 18: with the anterior capsule in the default elbow, just
    // taut at straight, the balance at -2.8° stalls at 1.5e-9 J against the
    // default 1e-9 J (1.5 µN over 1 mm); 1e-8 J (10 µN) is a thousandth of
    // the 0.01 N this test counts as contact. Joint round J24: with the
    // radius turning about the measured axis (0.4 mm off the head's centre)
    // the balance at -2.2° stalls at 2.0e-8 J; 1e-7 J (100 µN over 1 mm) is
    // still a hundredth of that contact threshold. A solver setting, not the
    // measured band (cdc-normal-rom), which is unchanged.
    let settings = biomech::joint::statics::StaticSettings {
        tolerance: 1e-7,
        ..Default::default()
    };
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    for tenths in (0..=150).map(|k| -k * 2) {
        let degrees = f64::from(tenths) / 10.0;
        q[flexion] = degrees.to_radians();
        let found = elbow
            .settle_observed(&q, &free, &Default::default(), settings, &mut |_| {})
            .map_err(|e| format!("at {degrees:+.1}°: {e:?}"))?;
        q.clone_from(&found.q);
        let kinematics = skeleton.kinematics(&found.q)?;
        let s = pair.state(&SkeletonState {
            skeleton,
            q: &found.q,
            kinematics: &kinematics,
            motion: None,
        })?;
        if s.force_on_surface.norm() > 0.01 {
            meets = Some(degrees);
            break;
        }
    }
    let meets = meets.ok_or("the stop never meets down to -30°")?;
    println!("the olecranon's stop first carries force at {meets:+.1}° (cdc-normal-rom: 3.85 ± 4.85° beyond straight)");
    assert!(meets < -0.8);
    assert!((-(3.85 + 2.0 * 4.85)..=-(3.85 - 2.0 * 4.85)).contains(&meets));
    Ok(())
}

/// The radius's path on the ulna through the forearm's whole range with the
/// DRUJ's contact, unloaded, the elbow extended and every loose coordinate
/// free: the lax joint's two slides (mm), the contact's force (N), area
/// (mm²) and peak pressure (MPa), and where its centre lies on the notch
/// (mm along the notch's dorsal direction from its middle, + dorsal), for
/// the report's comparison with `gordon2006jb` (2-10 N in unresisted
/// rotation), `olerud1988` and `li2026druj` (the head's place in the notch).
#[test]
#[ignore = "a survey for the report (about a minute)"]
fn druj_contact_through_rotation() -> TestResult {
    let paths = match std::env::var("JR17_PATHS").as_deref() {
        Ok("lax") => ForearmPaths::PIVOTED_LAX,
        _ => common::forearm_variant::paths().unwrap_or(ForearmPaths::PIVOTED_CONTACT),
    };
    let elbow = model(paths, false)?;
    let c = elbow.coordinates;
    let spring = elbow.druj.as_ref().ok_or("no DRUJ spring")?;
    let contact = elbow.druj_contact.clone();
    let rotation = elbow
        .arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?;
    let skeleton = elbow.arm.model.skeleton();
    // The notch's middle and its dorsal direction, in the radius's frame
    // (parallel to the world in the reference pose).
    let notch = contact.as_ref().map(|pair| {
        let area: f64 = pair.points.iter().map(|p| p.area).sum();
        let mid = pair
            .points
            .iter()
            .fold(Vector3::zeros(), |s, p| s + p.position * p.area)
            / area;
        mid
    });
    println!(
        "rotation (deg) | DRUJ slides dorsal, across (mm) | contact force (N), area (mm2), peak (MPa) | \
         centre from the notch's middle along the dorsal slide (mm)"
    );
    let mut angles: Vec<f64> = (-17..=15).map(|k| 5.0 * f64::from(k)).collect();
    angles.push(76.9);
    for degrees in angles {
        let mut q = DVector::zeros(elbow.arm.coordinates.len());
        q[rotation] = degrees.to_radians();
        let Ok(found) = elbow.settle(&q, &c.free(), &Default::default()) else {
            println!("{degrees:+6.1} | no balance");
            continue;
        };
        let kinematics = skeleton.kinematics(&found.q)?;
        let state = SkeletonState {
            skeleton,
            q: &found.q,
            kinematics: &kinematics,
            motion: None,
        };
        let s = spring.state(&state)?;
        let (force, area, peak, along) = match (&contact, notch) {
            (Some(pair), Some(mid)) => {
                let cs = pair.state(&state)?;
                let along = contact_centre(pair, &state)?
                    .map(|centre| 1e3 * (centre - mid).dot(&spring.dorsal_in_ulna));
                (
                    cs.force_on_surface.norm(),
                    cs.area * 1e6,
                    cs.peak_pressure * 1e-6,
                    along,
                )
            }
            _ => (0.0, 0.0, 0.0, None),
        };
        println!(
            "{degrees:+6.1} | {:+.3} {:+.3} | {force:.2} {area:.1} {peak:.2} | {}",
            1e3 * s.dorsal,
            1e3 * s.lateral,
            along.map_or("-".into(), |a| format!("{a:+.2}"))
        );
    }
    Ok(())
}

/// The DRUJ's contact force as a share of one rotator's tension, like for
/// like with `gordon2006` (abstract; 7 cadaver forearms, an instrumented
/// ulnar head, each muscle loaded alone at 10-80 N: biceps 8-33 %,
/// pronator teres 6-19 %, supinator 4-9 %, pronator quadratus 2-10 %,
/// roughly linear): the forearm held at each rotation, the elbow at 90°,
/// every loose coordinate free, the muscle at 20, 40 and 80 N (biceps
/// shared by its two heads by their peak forces).
#[test]
#[ignore = "a survey for the report (seconds)"]
fn druj_contact_under_one_rotator() -> TestResult {
    let elbow = model(ForearmPaths::PIVOTED_CONTACT, false)?;
    let c = elbow.coordinates;
    let pair = elbow.druj_contact.clone().ok_or("no contact")?;
    let rotation = elbow
        .arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?;
    let skeleton = elbow.arm.model.skeleton();
    let muscles = elbow.arm.model.muscles();
    let peak = |name: &str| {
        muscles
            .iter()
            .find(|m| m.name == name)
            .map_or(0.0, |m| m.parameters.max_isometric_force)
    };
    let groups: [(&str, Vec<&str>); 4] = [
        ("biceps", vec!["biceps_long", "biceps_short"]),
        (
            "pronator teres",
            vec!["pronator_teres", "pronator_teres_ulnar"],
        ),
        ("supinator", vec!["supinator"]),
        ("pronator quadratus", vec!["pronator_quadratus"]),
    ];
    println!("muscle | rotation (deg) | tension (N) | DRUJ contact force (N) | share (%)");
    for (label, names) in &groups {
        let total: f64 = names.iter().map(|n| peak(n)).sum();
        for degrees in [-45.0, 0.0, 45.0] {
            for tension in [20.0, 40.0, 80.0] {
                let mut tensions = vec![0.0; muscles.len()];
                for name in names {
                    let index = elbow.arm.muscle(name).ok_or("no muscle")?;
                    tensions[index] = tension * peak(name) / total;
                }
                let mut q = DVector::zeros(elbow.arm.coordinates.len());
                q[rotation] = f64::to_radians(degrees);
                q[c.flexion] = f64::to_radians(90.0);
                let loads = biomech_arm::real_elbow::Loads {
                    muscle_tensions: tensions,
                    ..Default::default()
                };
                let Ok(found) = elbow.settle(&q, &c.free(), &loads) else {
                    println!("{label} | {degrees:+.0} | {tension:.0} | no balance");
                    continue;
                };
                let kinematics = skeleton.kinematics(&found.q)?;
                let s = pair.state(&SkeletonState {
                    skeleton,
                    q: &found.q,
                    kinematics: &kinematics,
                    motion: None,
                })?;
                let force = s.force_on_surface.norm();
                println!(
                    "{label} | {degrees:+.0} | {tension:.0} | {force:.2} | {:.1}",
                    100.0 * force / tension
                );
            }
        }
    }
    Ok(())
}

/// The olecranon's contact as the elbow is pushed into hyperextension: the
/// hinge held at each flexion (degrees) with every other loose coordinate
/// free, the stop's force (N), its moment about the trochlea's axis (N·m,
/// positive flexing) and area; then the flexion free under an extending moment on
/// `elbow_flexion`, with and without the stop, for the report's comparison
/// with the measured passive hyperextension (`cdc-normal-rom`'s public
/// dataset: 3.85 ± 4.85°, 674 people, supine goniometry).
#[test]
#[ignore = "a survey for the report (about a minute)"]
fn olecranon_stop_in_hyperextension() -> TestResult {
    let with = model(ForearmPaths::PIVOTED_LAX, true)?;
    let without = model(ForearmPaths::PIVOTED_LAX, false)?;
    let pair = with.olecranon.clone().ok_or("no olecranon stop")?;
    let flexion = with.coordinates.flexion;
    let axis = Vector3::from(with.definition.humeroulnar.axis).normalize();
    let point = Vector3::from(with.definition.humeroulnar.axis_point);
    let skeleton = with.arm.model.skeleton();
    let free: Vec<usize> = with
        .coordinates
        .free()
        .into_iter()
        .filter(|&i| i != flexion)
        .collect();
    println!(
        "held flexion (deg) | stop force (N) | moment about the trochlea's axis (N·m) | area (mm2)"
    );
    for tenths in [20, 0, -8, -15, -20, -30, -40, -50, -60] {
        let degrees = f64::from(tenths) / 10.0;
        let mut q = DVector::zeros(with.arm.coordinates.len());
        q[flexion] = degrees.to_radians();
        let Ok(found) = with.settle(&q, &free, &Default::default()) else {
            println!("{degrees:+5.1} | no balance");
            continue;
        };
        let kinematics = skeleton.kinematics(&found.q)?;
        let s = pair.state(&SkeletonState {
            skeleton,
            q: &found.q,
            kinematics: &kinematics,
            motion: None,
        })?;
        let moment = (s.moment_on_surface - point.cross(&s.force_on_surface)).dot(&axis);
        println!(
            "{degrees:+5.1} | {:.2} | {moment:+.3} | {:.1}",
            s.force_on_surface.norm(),
            s.area * 1e6
        );
    }
    println!("extending moment (N·m) | flexion reached with the stop / without (deg)");
    for moment in [0.5, 1.0, 2.0, 5.0] {
        let mut reached = Vec::new();
        for elbow in [&with, &without] {
            let q = DVector::zeros(elbow.arm.coordinates.len());
            let loads = biomech_arm::real_elbow::Loads {
                coordinate_forces: vec![(flexion, -moment)],
                ..Default::default()
            };
            let mut free = elbow.coordinates.free();
            free.push(flexion);
            reached.push(match elbow.settle(&q, &free, &loads) {
                Ok(found) => format!("{:+.2}", found.q[flexion].to_degrees()),
                Err(_) => "no balance".into(),
            });
        }
        println!("{moment:.1} | {} / {}", reached[0], reached[1]);
    }
    Ok(())
}
