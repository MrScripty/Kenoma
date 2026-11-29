//! Joint round 14: the distal radio-ulnar joint's laxity
//! (`ForearmPaths::druj`, `reports/joint-round14.md` section 3).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::joint::SkeletonState;
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::druj_laxity::DRUJ_MEASURED;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::forearm_paths::ForearmPaths;
use biomech_arm::real_elbow::{ElbowDefinition, ElbowOptions, RealElbow, PIVOT_BODY};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::DVector;

const HELD: [&str; 5] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "wrist_flexion",
    "wrist_deviation",
];

fn model(paths: ForearmPaths) -> Result<RealElbow, Box<dyn Error>> {
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    arm.gravity = [0.0; 3];
    let definition: ElbowDefinition = serde_json::from_str(ATLAS_SEATED_ELBOW_JSON)?;
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        definition,
        Tendon::Rigid,
        &ElbowOptions {
            forearm: Some(paths),
            ..ElbowOptions::cadaver()
        },
    )?)
}

#[test]
fn the_lax_pivot_slides_on_the_ulna_at_the_measured_stiffness() -> TestResult {
    let pin = model(ForearmPaths::PIVOTED)?;
    let lax = model(ForearmPaths::PIVOTED_LAX)?;
    // Two slides more, on the pivot body, both free and both slides.
    assert_eq!(pin.arm.coordinates.len() + 2, lax.arm.coordinates.len());
    assert!(pin.coordinates.druj_slides.is_none() && pin.druj.is_none());
    let slides = lax.coordinates.druj_slides.ok_or("no DRUJ slides")?;
    assert!(lax.arm.body(PIVOT_BODY).is_some());
    for index in slides {
        assert!(lax.coordinates.free().contains(&index));
        assert!(lax.coordinates.is_slide(index));
    }
    let spring = lax.druj.as_ref().ok_or("no DRUJ spring")?;
    let rotation = lax
        .arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?;
    let skeleton = lax.arm.model.skeleton();
    // A slide of 1 mm stretches the spring by 1 mm, at the measured
    // stiffness for the rotation: orbay2021's 4.38 N/mm in neutral, 5.68 at
    // 60° of pronation; across the joint lamas2023's 17.7 N/mm.
    for (degrees, slide, k) in [
        (0.0, 0, DRUJ_MEASURED.dorsal[1]),
        (60.0, 0, DRUJ_MEASURED.dorsal[2]),
        (-60.0, 0, DRUJ_MEASURED.dorsal[0]),
        (0.0, 1, DRUJ_MEASURED.across),
    ] {
        let mut q = DVector::zeros(lax.arm.coordinates.len());
        q[rotation] = f64::to_radians(degrees);
        q[slides[slide]] = 1e-3;
        let kinematics = skeleton.kinematics(&q)?;
        let found = spring.state(&SkeletonState {
            skeleton,
            q: &q,
            kinematics: &kinematics,
            motion: None,
        })?;
        let force = found.force_on_radius.norm();
        assert!((found.rotation - f64::to_radians(degrees)).abs() < 1e-6);
        assert!(
            (force - k * 1e-3).abs() < 0.02 * k * 1e-3,
            "{degrees}°: {force} N"
        );
    }
    Ok(())
}

/// Joint round 16 (`reports/joint-round16.md` section 2): the radius's path
/// on the ulna at the distal radio-ulnar joint through the forearm's whole
/// range, unloaded, the elbow extended and every loose coordinate free: the
/// lax joint's two slides (dorsal and across, mm) at each rotation, with
/// their directions in the reference pose, for
/// `tools/research/jr16/druj_rotation.py --path`. The model has no contact
/// between the ulnar head and the sigmoid notch, so nothing here limits the
/// rotation; the printout shows how far the radius moves off a pure turn.
#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round16.md"]
fn druj_path_through_rotation() -> TestResult {
    let elbow = model(ForearmPaths::PIVOTED_LAX)?;
    let c = elbow.coordinates;
    let spring = elbow.druj.as_ref().ok_or("no DRUJ spring")?;
    let rotation = elbow
        .arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?;
    let skeleton = elbow.arm.model.skeleton();
    let (d, l) = (spring.dorsal_in_ulna, spring.lateral_in_ulna);
    println!(
        "directions {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}",
        d.x, d.y, d.z, l.x, l.y, l.z
    );
    let mut angles: Vec<f64> = (-17..=15).map(|k| 5.0 * f64::from(k)).collect();
    angles.push(76.9);
    for degrees in angles {
        let mut q = DVector::zeros(elbow.arm.coordinates.len());
        q[rotation] = degrees.to_radians();
        let Ok(found) = elbow.settle(&q, &c.free(), &Default::default()) else {
            println!("# {degrees:+.1}: no balance");
            continue;
        };
        let kinematics = skeleton.kinematics(&found.q)?;
        let state = spring.state(&SkeletonState {
            skeleton,
            q: &found.q,
            kinematics: &kinematics,
            motion: None,
        })?;
        println!(
            "{degrees:+.1} {:+.4} {:+.4}",
            1e3 * state.dorsal,
            1e3 * state.lateral
        );
    }
    Ok(())
}
