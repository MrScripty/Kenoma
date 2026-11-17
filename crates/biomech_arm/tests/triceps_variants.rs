//! Tissue round 12, the triceps: the line model's triceps under the variant
//! `KENOMA_VARIANT` names (`common::variant`; the committed model when
//! unset), for the round's report:
//!
//! ```text
//! KENOMA_VARIANT=medial-75 cargo test -p biomech_arm --test triceps_variants -- --ignored --nocapture
//! ```
//!
//! The parameters of each head, its fibres' normalised length over the
//! elbow's range, and the elbow's strength against the 30 men of Frey-Law
//! et al. 2012 and the five men of Holzbaur et al. 2007 (the measurements of
//! `atlas_arm.rs`, which hold the committed model to them).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use biomech::model::Tendon;
use biomech_arm::Arm;
use common::{
    measurements, norm_fibre_length, number, pose, row, scaled_atlas, strength, TestResult,
};

/// The muscles reported: the three heads and, in a variant that has it,
/// the articularis cubiti.
const MUSCLES: [&str; 4] = [
    "triceps_long",
    "triceps_lateral",
    "triceps_medial",
    "articularis_cubiti",
];

#[test]
#[ignore = "a measurement for the round's report; seconds"]
fn measure_the_triceps_of_the_variant() -> TestResult {
    println!("model: {}", common::variant::name());
    let arm = Arm::assemble(common::variant::arm_definition()?, Tendon::Rigid)?;
    println!("| muscle | optimal fibre length | tendon slack | pennation | peak force |");
    println!("|---|---|---|---|---|");
    for name in MUSCLES {
        let Some(index) = arm.muscle(name) else {
            continue;
        };
        let p = &arm.model.muscles()[index].parameters;
        println!(
            "| {name} | {:.1} mm | {:.1} mm | {:.1}° | {:.1} N |",
            p.optimal_fiber_length * 1e3,
            p.tendon_slack_length * 1e3,
            p.pennation_at_optimal.to_degrees(),
            p.max_isometric_force
        );
    }
    // Normalised fibre length with the tendon at slack length, shoulder and
    // forearm at zero, over the elbow's range.
    let angles: Vec<f64> = (0..=29).map(|k| f64::from(k) * 5.0).collect();
    print!("\n| elbow |");
    for name in MUSCLES.iter().filter(|name| arm.muscle(name).is_some()) {
        print!(" {name} |");
    }
    println!();
    for angle in &angles {
        let q = pose(&arm, &[("elbow_flexion", *angle)])?;
        print!("| {angle:.0}° |");
        for name in MUSCLES.iter().filter(|name| arm.muscle(name).is_some()) {
            print!(" {:.3} |", norm_fibre_length(&arm, name, &q)?);
        }
        println!();
    }

    // Elbow strength against Frey-Law et al. 2012 (30 men), as atlas_arm.rs.
    let subjects = measurements("c_freylaw2012_table1_subjects.csv")?;
    let men = row(&subjects, "group", "men")?;
    let scaled = scaled_atlas(
        number(men, "height_mean_m")?,
        number(men, "body_mass_mean_kg")?,
    )?;
    let table = measurements("c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv")?;
    println!("\n| direction | elbow | model | measured mean (SD) | difference in SDs |");
    println!("|---|---|---|---|---|");
    for direction in ["flexion", "extension"] {
        for found in table.iter().filter(|row| {
            row.get("direction").map(String::as_str) == Some(direction)
                && row.get("contraction").map(String::as_str) == Some("isometric")
                && row.get("sex").map(String::as_str) == Some("male")
        }) {
            let angle = number(found, "elbow_angle_rad")?.to_degrees();
            let (mean, sd) = (
                number(found, "peak_torque_mean_Nm")?,
                number(found, "peak_torque_sd_Nm")?,
            );
            let q = pose(
                &scaled,
                &[
                    ("shoulder_flexion", 25.0),
                    ("elbow_flexion", angle),
                    ("forearm_pronation", -75.0),
                ],
            )?;
            let (flexion, extension) = strength(&scaled, "elbow_flexion", &q)?;
            let model = if direction == "flexion" {
                flexion
            } else {
                extension
            };
            println!(
                "| {direction} | {angle:.0}° | {model:.1} N·m | {mean} ({sd}) | {:+.2} |",
                (model - mean) / sd
            );
        }
    }

    // Against each of the five men of Holzbaur et al. 2007, at 90°.
    let table = measurements("c_holzbaur2007mom_table1_max_isometric_moments.csv")?;
    let (mut flexion_ratios, mut extension_ratios) = (Vec::new(), Vec::new());
    for man in table.iter().filter(|row| {
        row.get("sex").map(String::as_str) == Some("male")
            && row.get("statistic").map(String::as_str) == Some("individual")
    }) {
        let arm = scaled_atlas(number(man, "height_m")?, number(man, "body_mass_kg")?)?;
        let q = pose(
            &arm,
            &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
        )?;
        let (flexion, extension) = strength(&arm, "elbow_flexion", &q)?;
        flexion_ratios.push(flexion / number(man, "elbow_flexion_moment_Nm")?);
        extension_ratios.push(extension / number(man, "elbow_extension_moment_Nm")?);
    }
    let mean = |ratios: &[f64]| ratios.iter().sum::<f64>() / ratios.len() as f64;
    println!(
        "\nHolzbaur 2007, five men at 90°: model over measured, flexion {:.3}, extension {:.3}",
        mean(&flexion_ratios),
        mean(&extension_ratios)
    );
    Ok(())
}
