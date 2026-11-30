//! Carpus round 3: the held-tendon pulley check restated for the wrist's
//! two joints in series. Beside the proximal row (one joint: the hand turns
//! about its own centre, on which the wrist's cylinders are centred) the
//! original statement must hold unchanged: a held tendon's moment arm about
//! wrist flexion is constant to within 4 % over ±45° and never exceeds its
//! cylinder's radius (since hand H2s, for a tendon with a cam, the cam's
//! radius at the angle). In series the row carries the cylinder, and
//! `crates/biomech_labs/tests/arm_catchup.rs` holds the restated bound.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::Arm;
use common::{moment_arm, pose};

type TestResult = Result<(), Box<dyn Error>>;

/// The tendons the held-tendons laboratory offers.
const HELD: [&str; 5] = [
    "extensor_carpi_radialis_brevis",
    "extensor_carpi_radialis_longus",
    "extensor_digitorum",
    "flexor_carpi_radialis",
    "flexor_digitorum_superficialis",
];

/// Hand round H2s (the lead's decision after H2r): this is a check of the
/// model's own construction, not of a measurement. Since hand H2r FDS's held
/// wrist cylinder carries a cam that gives it its measured levers
/// (`armstrong1978`, `rolecki1978`: 14.9 mm in flexion, 10.3 in extension),
/// so its spool's radius changes with the angle by construction. The check
/// is restated against the cam's radius at each angle
/// ([`Arm::held_radius`]): the lever, less what the cam adds beyond its
/// straight radius, stays within 4 % of its value with the wrist straight,
/// and the lever never exceeds the cam's radius there. For a tendon
/// without a cam that radius is the cylinder's, and the check is the
/// original one unchanged.
#[test]
fn beside_the_row_a_held_tendon_is_a_pulley_of_its_cylinders_radius() -> TestResult {
    let definition: ArmDefinition = common::variant::arm_definition()?;
    let arm = Arm::assemble(definition.with_wrist_beside_row(), Tendon::Rigid)?;
    let wrist = arm.coordinate("wrist_flexion").ok_or("no wrist")?;
    for muscle in HELD {
        let at = |angle: f64| -> Result<(f64, f64), Box<dyn Error>> {
            let q = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", angle)])?;
            let radius = arm.held_radius(muscle, wrist, &q)?.ok_or("no held wrap")?;
            Ok((moment_arm(&arm, muscle, "wrist_flexion", &q)?.abs(), radius))
        };
        let (straight, radius_straight) = at(0.0)?;
        let mut largest: f64 = 0.0;
        let mut angle = -60.0;
        while angle <= 60.0 {
            let (found, radius) = at(angle)?;
            largest = largest.max(found);
            if f64::abs(angle) <= 45.0 {
                // The lever less what the cam adds beyond its straight
                // radius: the spool's own part.
                let own = found - (radius - radius_straight);
                assert!(
                    (own / straight - 1.0).abs() < 0.04,
                    "{muscle} at {angle}°: {found} on {radius} against {straight} on {radius_straight}"
                );
            }
            assert!(
                found <= radius * 1.0001,
                "{muscle} at {angle}°: beyond {radius}"
            );
            angle += 5.0;
        }
        println!(
            "{muscle}: radius straight {:.2} mm, lever straight {:.2}, largest {:.2}",
            radius_straight * 1e3,
            straight * 1e3,
            largest * 1e3
        );
    }
    Ok(())
}
