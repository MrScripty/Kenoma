//! Own-mesh stage 4b: a muscle's moment arm about one coordinate over a
//! range of elbow flexion, read from any arm definition (the committed one,
//! a variant's, or one edited to remove a wrapping surface), so that a
//! lever's peak can be traced to the part of the path that sets it.
//!
//! ```text
//! cargo run --profile measure -p biomech_arm --example elbow_levers -- \
//!     <arm.json> <coordinate> <muscle>[,<muscle>...] [name=degrees ...]
//! ```
//!
//! Prints, for elbow flexion 0 to 140° in steps of 10°, each muscle's moment
//! arm (mm) about `coordinate`, then each muscle's peak over 20 to 120° in
//! steps of 1° (as the Murray test takes it). The other coordinates are zero but those set
//! as `name=degrees`; the lumped grasp, when the arm has one, at its
//! reference angle (as the tests' `pose`).

// Every index comes from the arm's own lookups (`Arm::coordinate`,
// `Arm::muscle`) or from the fixed-length vectors built here, as in the
// crate's tests.
#![allow(clippy::indexing_slicing)]

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::Arm;
use nalgebra::DVector;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [file, coordinate, muscles, rest @ ..] = arguments.as_slice() else {
        return Err("usage: elbow_levers <arm.json> <coordinate> <muscles> [name=degrees ...]".into());
    };
    let arm = Arm::from_json(&std::fs::read_to_string(file)?, Tendon::Rigid)?;
    let mut q = DVector::zeros(arm.coordinates.len());
    if let Some(index) = arm.coordinate(biomech_arm::grasp::GRASP) {
        q[index] = arm.coordinates[index].reference;
    }
    for setting in rest {
        let (name, value) = setting
            .split_once('=')
            .ok_or_else(|| format!("`{setting}` is not name=degrees"))?;
        let index = arm
            .coordinate(name)
            .ok_or_else(|| format!("no coordinate {name}"))?;
        q[index] = value.parse::<f64>()?.to_radians();
    }
    let about = arm
        .coordinate(coordinate)
        .ok_or_else(|| format!("no coordinate {coordinate}"))?;
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow_flexion")?;
    let names: Vec<&str> = muscles.split(',').collect();
    let indices = names
        .iter()
        .map(|name| arm.muscle(name).ok_or_else(|| format!("no muscle {name}")))
        .collect::<Result<Vec<_>, _>>()?;
    println!("elbow_deg {}", names.join(" "));
    let mut peaks = vec![(0.0_f64, 0.0_f64); names.len()];
    for step in 0..=140 {
        let degrees = f64::from(step);
        let mut pose = q.clone();
        pose[elbow] = degrees.to_radians();
        let mut row = format!("{degrees:.0}");
        for (k, &index) in indices.iter().enumerate() {
            let value = match arm.model.muscles()[index]
                .path
                .state(arm.model.skeleton(), &pose)
            {
                Ok(state) => state.moment_arms[about],
                Err(error) => {
                    row.push_str(&format!(" ({error})"));
                    continue;
                }
            };
            row.push_str(&format!(" {:.2}", value * 1e3));
            if (20.0..=120.0).contains(&degrees) && value.abs() > peaks[k].0.abs() {
                peaks[k] = (value, degrees);
            }
        }
        if step % 10 == 0 {
            println!("{row}");
        }
    }
    for (name, (value, degrees)) in names.iter().zip(peaks) {
        println!("peak {name}: {:.2} mm at {degrees:.0}°", value * 1e3);
    }
    Ok(())
}
