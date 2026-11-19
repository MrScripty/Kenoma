//! Carpus round 3: the held-tendon pulley check restated for the wrist's
//! two joints in series. Beside the proximal row (one joint: the hand turns
//! about its own centre, on which the wrist's cylinders are centred) the
//! original statement must hold unchanged: a held tendon's moment arm about
//! wrist flexion is constant to within 4 % over ±45° and never exceeds its
//! cylinder's radius. In series the row carries the cylinder, and
//! `crates/biomech_labs/tests/arm_catchup.rs` holds the restated bound.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::{ArmDefinition, Surface};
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

#[test]
fn beside_the_row_a_held_tendon_is_a_pulley_of_its_cylinders_radius() -> TestResult {
    let definition: ArmDefinition = serde_json::from_str(biomech_arm::ATLAS_ARM_JSON)?;
    let arm = Arm::assemble(definition.with_wrist_beside_row(), Tendon::Rigid)?;
    for muscle in HELD {
        let radius = arm
            .definition
            .muscles
            .iter()
            .find(|found| found.name == muscle)
            .ok_or("no muscle")?
            .wraps
            .iter()
            .find_map(|wrap| match wrap.surface {
                Surface::Cylinder {
                    radius, held: true, ..
                } => Some(radius),
                _ => None,
            })
            .ok_or("no held wrap")?;
        let at = |angle: f64| -> Result<f64, Box<dyn Error>> {
            let q = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", angle)])?;
            Ok(moment_arm(&arm, muscle, "wrist_flexion", &q)?.abs())
        };
        let straight = at(0.0)?;
        let mut largest: f64 = 0.0;
        let mut angle = -60.0;
        while angle <= 60.0 {
            let found = at(angle)?;
            largest = largest.max(found);
            if f64::abs(angle) <= 45.0 {
                assert!(
                    (found / straight - 1.0).abs() < 0.04,
                    "{muscle} at {angle}°: {found} against {straight}"
                );
            }
            assert!(
                found <= radius * 1.0001,
                "{muscle} at {angle}°: beyond {radius}"
            );
            angle += 5.0;
        }
        println!(
            "{muscle}: radius {:.2} mm, straight {:.2}, largest {:.2}",
            radius * 1e3,
            straight * 1e3,
            largest * 1e3
        );
    }
    Ok(())
}
