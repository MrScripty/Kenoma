//! The long head of biceps at the shoulder (issue I54): its path over the
//! head of the humerus into the groove between the tubercles, against what
//! two cadaver studies measured of it. Nothing here was used to place the
//! path, which is found on the bone (`arm_builder`'s `bicipital_groove.rs`).
//!
//! - **Signs of its levers**: `itoi2008` (abstract; 10 shoulders, tendon
//!   excursion): "a flexor, horizontal flexor, and abductor"; "an internal
//!   rotator in flexion and an external rotator in abduction".
//! - **Sliding in the groove**: `lamplot2020` (full; 10 fresh-frozen
//!   forequarters, Table 1): the tendon's movement against the humerus from
//!   the arm at the side to three positions of flexion, elbow at 90 degrees.
//!
//! The shoulder blade is fixed here, so the arm's angle is the angle at the
//! glenohumeral joint, which is what both studies set.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::girdle::Girdle;
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// A name to print, the coordinate, the pose in degrees and the sign.
type SignCheck<'a> = (&'a str, &'a str, &'a [(&'a str, f64)], f64);

const MUSCLE: &str = "biceps_long";

fn pose(arm: &Arm, degrees: &[(&str, f64)]) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = arm.reference_pose() * 0.0;
    for (name, value) in [("elbow_flexion", 90.0)].iter().chain(degrees) {
        let index = arm.coordinate(name).ok_or("no such coordinate")?;
        q[index] = value.to_radians();
    }
    Ok(q)
}

/// The path's length and its lever about `coordinate`, in mm.
fn length_and_lever(
    arm: &Arm,
    coordinate: &str,
    degrees: &[(&str, f64)],
) -> Result<(f64, f64), Box<dyn Error>> {
    let muscle = arm.muscle(MUSCLE).ok_or("no long head of biceps")?;
    let index = arm.coordinate(coordinate).ok_or("no such coordinate")?;
    let state = arm.model.muscles()[muscle]
        .path
        .state(arm.model.skeleton(), &pose(arm, degrees)?)?;
    Ok((state.length * 1e3, state.moment_arms[index] * 1e3))
}

#[test]
fn its_levers_have_the_measured_signs() -> TestResult {
    let arm = Arm::atlas(Tendon::Rigid)?;
    let checks: [SignCheck; 5] = [
        ("flexor", "shoulder_flexion", &[], 1.0),
        ("abductor", "shoulder_abduction", &[], 1.0),
        (
            "abductor, the arm raised 45 degrees",
            "shoulder_abduction",
            &[("shoulder_abduction", 45.0)],
            1.0,
        ),
        (
            "internal rotator in flexion",
            "shoulder_rotation",
            &[("shoulder_flexion", 90.0)],
            1.0,
        ),
        (
            "external rotator in abduction",
            "shoulder_rotation",
            &[("shoulder_abduction", 90.0)],
            -1.0,
        ),
    ];
    for (what, coordinate, degrees, sign) in checks {
        let (_, lever) = length_and_lever(&arm, coordinate, degrees)?;
        println!("{what}: {lever:.1} mm");
        // More than a millimetre the measured way: a lever, not a rounding.
        assert!(lever * sign > 1.0, "{what}: {lever:.1} mm");
    }
    Ok(())
}

#[test]
fn it_slides_in_its_groove_as_measured_in_flexion() -> TestResult {
    let arm = Arm::atlas(Tendon::Rigid)?;
    let (side, _) = length_and_lever(&arm, "shoulder_flexion", &[])?;
    // Flexion in degrees; the measured sliding up the arm, mean and SD in mm.
    for (flexion, mean, sd) in [(-30.0, -9.4, 3.9), (45.0, 6.9, 2.5), (90.0, 8.5, 3.6)] {
        let (length, _) =
            length_and_lever(&arm, "shoulder_flexion", &[("shoulder_flexion", flexion)])?;
        let slid = side - length;
        println!(
            "flexion {flexion}: slid {slid:.1} mm, measured {mean} (SD {sd}), {:+.1} SD",
            (slid - mean) / sd
        );
        assert!(
            (slid - mean).abs() < 2.0 * sd,
            "flexion {flexion}: {slid:.1} mm against {mean} (SD {sd})"
        );
    }
    // Not asserted: mcgahan2013's 19.4 (SD 5.4) mm takes in the humerus's
    // rotation at every angle in the scapular plane, another protocol.
    let (raised, _) =
        length_and_lever(&arm, "shoulder_abduction", &[("shoulder_abduction", 90.0)])?;
    println!("abduction 0 to 90: slid {:.1} mm", side - raised);
    Ok(())
}

/// The tendon lies on the upper side of the humeral head, not under it.
#[test]
fn it_passes_over_the_top_of_the_humeral_head() -> TestResult {
    let arm = Arm::atlas(Tendon::Rigid)?;
    let muscle = arm.muscle(MUSCLE).ok_or("no long head of biceps")?;
    // The head turns about its centre, which the shoulder blade carries.
    let q = pose(&arm, &[])?;
    let humerus = arm.body("humerus").ok_or("no humerus")?;
    let centre = arm
        .definition
        .landmarks
        .iter()
        .find(|l| l.name == "shoulder_centre")
        .map(|l| Vector3::from(l.at))
        .ok_or("no centre of the shoulder")?;
    let centre = arm.carried(humerus, &centre, &arm.model.skeleton().kinematics(&q)?)?;
    let state = arm.model.muscles()[muscle]
        .path
        .state(arm.model.skeleton(), &q)?;
    let near: Vec<_> = state
        .points
        .iter()
        .map(|p| p - centre)
        .filter(|p| p.norm() < 0.0235)
        .collect();
    assert!(near.len() > 3, "the path does not touch the head");
    let lowest = near.iter().map(|p| p.y).fold(f64::MAX, f64::min);
    println!(
        "lowest on the head: {:+.1} mm from its centre",
        lowest * 1e3
    );
    // Every part of it on the head is above the head's centre.
    assert!(lowest > 0.0, "{:.1} mm", lowest * 1e3);
    Ok(())
}

/// One tendon has one slack length: with the arm at the side, where the
/// fixed and the moving girdle stand alike, both heads' fibres are as long
/// in either. (Their operating length was measured with the arm raised 85
/// degrees in living people, whose shoulder blade had turned; until issue
/// I54 the fixed girdle was calibrated as if it had not, and the long head's
/// fibres were 0.07 of their optimal length longer than the moving one's.)
#[test]
fn the_fibres_at_the_side_do_not_depend_on_the_girdle() -> TestResult {
    let fixed = Arm::atlas_with(Tendon::Rigid, Girdle::Fixed)?;
    let moving = Arm::atlas_with(Tendon::Rigid, Girdle::Rhythm)?;
    for name in [MUSCLE, "biceps_short"] {
        let fibre = |arm: &Arm| -> Result<f64, Box<dyn Error>> {
            let index = arm.muscle(name).ok_or("no such muscle")?;
            let muscle = &arm.model.muscles()[index];
            let q = pose(arm, &[("elbow_flexion", 25.0)])?;
            let length = muscle.path.state(arm.model.skeleton(), &q)?.length;
            let parameters = &muscle.parameters;
            Ok((length - parameters.tendon_slack_length) / parameters.optimal_fiber_length)
        };
        let (one, other) = (fibre(&fixed)?, fibre(&moving)?);
        println!("{name} at the side: {one:.3} fixed, {other:.3} moving");
        assert!((one - other).abs() < 0.005, "{name}: {one:.3}, {other:.3}");
    }
    Ok(())
}
