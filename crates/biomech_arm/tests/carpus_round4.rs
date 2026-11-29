//! Carpus round 4: the path of extensor carpi ulnaris (ECU) over the distal
//! ulna. Its tendon is held on the ulna where its subsheath ends, in the
//! groove on the back of the ulnar head beside the styloid (`nemeth2015`,
//! `shoap2024`), and over the triquetrum by the extensor retinaculum
//! (carpus round 3; `omokawa2021`). These tests check that placement and
//! compare ECU's deviation moment arm, as the forearm turns, with the one
//! study read in full that measured it in three rotations (`loren1996`).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::Arm;
use common::{mean_moment_arm, TestResult};
use nalgebra::Vector3;

const HEADS: [&str; 2] = ["extensor_carpi_ulnaris", "extensor_carpi_ulnaris_ulnar"];

#[test]
fn the_held_point_on_the_ulna_lies_in_the_groove_beside_the_styloid() -> TestResult {
    // With the styloid at 12 o'clock on the ulnar head, the groove lies at
    // 1 o'clock in 4 and at 2 o'clock in 2 of 6 wrists (nemeth2015): 40°
    // by number, towards the radius over the back of the head. Measured
    // about the forearm's axis, as the builder places it.
    let arm = common::variant::arm(Tendon::Rigid)?;
    let definition = &arm.definition;
    let radius = definition
        .bodies
        .iter()
        .find(|body| body.name == "radius")
        .ok_or("no radius")?;
    let centre = Vector3::from(radius.joint_centre);
    let axis = Vector3::from(radius.joints[0].axis).normalize();
    let mark = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        Ok(Vector3::from(
            definition
                .landmarks
                .iter()
                .find(|mark| mark.name == name)
                .ok_or_else(|| format!("no landmark {name}"))?
                .at,
        ))
    };
    let across = |v: Vector3<f64>| v - axis * v.dot(&axis);
    let styloid = across(mark("ulnar_styloid")? - centre).normalize();
    let towards_radius = across(mark("radial_styloid")? - mark("ulnar_styloid")?).normalize();
    for head in HEADS {
        let muscle = definition
            .muscles
            .iter()
            .find(|muscle| muscle.name == head)
            .ok_or("no muscle")?;
        let held = muscle
            .points
            .iter()
            .find(|point| point.body == "ulna" && muscle.points[0].at != point.at)
            .ok_or("no held point on the ulna")?;
        let off = across(Vector3::from(held.at) - centre);
        let angle = off.normalize().angle(&styloid).to_degrees();
        println!(
            "{head}: {angle:.1}° from the styloid, {:.1} mm from the forearm's axis",
            off.norm() * 1e3
        );
        assert!((angle - 40.0).abs() < 0.5, "{head}: {angle:.1}°");
        // On the radial side of the styloid.
        assert!(off.normalize().dot(&towards_radius) > styloid.dot(&towards_radius));
    }
    Ok(())
}

/// ECU's deviation moment arm, the two heads weighted by peak force,
/// averaged over the ulnar deviation `loren1996`'s curves span (10° radial
/// to 15° ulnar), with the elbow at 90° as there, at forearm rotation
/// `pronation` (degrees).
fn deviation_arm(arm: &Arm, pronation: f64) -> Result<f64, Box<dyn Error>> {
    let sweep = [-10.0, -5.0, 0.0, 5.0, 10.0, 15.0];
    let held = [("elbow_flexion", 90.0), ("forearm_pronation", pronation)];
    let (mut sum, mut total) = (0.0, 0.0);
    for head in HEADS {
        let index = arm.muscle(head).ok_or("no muscle")?;
        let force = arm.model.muscles()[index].parameters.max_isometric_force;
        sum += force * mean_moment_arm(arm, head, "wrist_deviation", &sweep, &held)?;
        total += force;
    }
    Ok(sum / total)
}

#[test]
fn ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996() -> TestResult {
    // Loren et al. (1996), appendix (read in full): ECU's deviation moment
    // arm against ulnar deviation x in five cadaver arms, elbow at 90°,
    // tendon excursion: 28.0 + 0.082x mm pronated, 28 neutral and 21
    // supinated (mean over x from -10 to 15: 28.2, 28 and 21). Table 2 gives
    // the peak as 29.3 (SE 1.8) mm, so the SD is about 1.8 x √5 = 4.0 mm
    // (derived). The study does not state how far the forearm was turned;
    // the model is shown at its limits and at 60°. Horii et al. (1993,
    // abstract only, a lead) report ECU's excursion in deviation rising
    // from 14 to 17 mm from supination to pronation, the same direction.
    //
    // FAILING, a measured disagreement (carpus round 4): the model's
    // moment arm falls as the forearm pronates where both studies have it
    // rise. The held point on the ulna is fixed to the ulna, and as the
    // forearm pronates it swings towards the palm against the carpus, so
    // that the path's span to the triquetrum leans across the wrist.
    let arm = common::variant::arm(Tendon::Rigid)?;
    let sd = 4.0;
    println!("forearm (degrees of pronation): model (mm) | loren1996 (mm) | difference in SDs");
    let mut found = Vec::new();
    for (label, pronation, measured) in [
        ("supinated, the model's limit", -85.0, 21.0),
        ("supinated 60°", -60.0, 21.0),
        ("neutral", 0.0, 28.0),
        ("pronated 60°", 60.0, 28.2),
        ("pronated, the model's limit", 77.0, 28.2),
    ] {
        let model = deviation_arm(&arm, pronation)? * 1e3;
        println!(
            "{label} ({pronation:+.0}): {model:.1} | {measured:.1} | {:+.1}",
            (model - measured) / sd
        );
        found.push((pronation, model));
    }
    let at = |p: f64| {
        found
            .iter()
            .find(|(q, _)| *q == p)
            .map_or(f64::NAN, |(_, m)| *m)
    };
    let change = at(77.0) - at(-85.0);
    println!("pronated less supinated: {change:+.1} mm | +7.2 mm (loren1996)");
    assert!(
        change >= 0.0,
        "ECU's deviation moment arm falls by {:.1} mm from supination to pronation",
        -change
    );
    Ok(())
}
