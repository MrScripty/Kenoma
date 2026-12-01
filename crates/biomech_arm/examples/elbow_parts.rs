//! Elbow round E1: each muscle's share of the elbow's moment in one pose,
//! read from any arm definition, so that a strength or a relaxed balance
//! can be traced to the muscles that set it.
//!
//! ```text
//! cargo run --profile measure -p biomech_arm --example elbow_parts -- \
//!     <arm.json> <strength|relaxed> [scale=<stature m>,<mass kg>] [name=degrees ...]
//! ```
//!
//! - `strength`: each muscle's moment about elbow flexion in a maximal
//!   flexion and a maximal extension effort, driven as
//!   `Protocol::Elbow` drives it (as `atlas_arm`'s Holzbaur test), with its
//!   moment arm, its path length and its fibres' length over optimal.
//! - `relaxed`: each muscle's relaxed (activation 0) moment about elbow
//!   flexion, tendons rigid, over the elbow angles 30 to 100° in steps of
//!   10°, with the coordinates named set; positive flexes.
//!
//! Muscles whose elbow moment arm is under 0.5 mm are left out.

// Every index comes from the arm's own lookups (`Arm::coordinate`) or from
// the fixed-length vectors built here, as in the crate's tests.
#![allow(clippy::indexing_slicing)]

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::strength::{Direction, Effort, Group, Protocol};
use biomech_arm::Arm;
use nalgebra::DVector;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [file, mode, rest @ ..] = arguments.as_slice() else {
        return Err(
            "usage: elbow_parts <arm.json> <strength|relaxed> [scale=H,M] [name=degrees ...]"
                .into(),
        );
    };
    let mut definition: ArmDefinition = serde_json::from_str(&std::fs::read_to_string(file)?)?;
    let mut settings = Vec::new();
    for setting in rest {
        let (name, value) = setting
            .split_once('=')
            .ok_or_else(|| format!("`{setting}` is not name=value"))?;
        if name == "scale" {
            let (stature, mass) = value.split_once(',').ok_or("scale=<stature>,<mass>")?;
            definition = definition.scaled(stature.parse()?, mass.parse()?)?;
        } else {
            settings.push((name.to_string(), value.parse::<f64>()?));
        }
    }
    let arm = Arm::assemble(definition, Tendon::Rigid)?;
    let mut q = DVector::zeros(arm.coordinates.len());
    if let Some(index) = arm.coordinate(biomech_arm::grasp::GRASP) {
        q[index] = arm.coordinates[index].reference;
    }
    for (name, value) in &settings {
        let index = arm
            .coordinate(name)
            .ok_or_else(|| format!("no coordinate {name}"))?;
        q[index] = value.to_radians();
    }
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow_flexion")?;
    match mode.as_str() {
        "strength" => strength(&arm, &q, elbow),
        "relaxed" => relaxed(&arm, &q, elbow),
        other => Err(format!("unknown mode {other}").into()),
    }
}

fn strength(arm: &Arm, q: &DVector<f64>, elbow: usize) -> Result<(), Box<dyn Error>> {
    let range = arm.coordinates[elbow].range.map(f64::to_degrees);
    let angle = q[elbow].to_degrees();
    println!("muscle lever_mm path_mm l_over_l0_active flexion_Nm extension_Nm activation_ext");
    let (mut flexing, mut extending) = (0.0, 0.0);
    for muscle in arm.model.muscles() {
        let path = muscle.path.state(arm.model.skeleton(), q)?;
        let lever = path.moment_arms[elbow];
        let group = Group::of(&muscle.name);
        let mut moments = [0.0; 2];
        let mut activations = [0.0; 2];
        let mut stretch = f64::NAN;
        for (k, direction) in [Direction::Positive, Direction::Negative]
            .into_iter()
            .enumerate()
        {
            let agonist = match direction {
                Direction::Positive => lever > 0.0,
                Direction::Negative => lever < 0.0,
            };
            let activation = Protocol::Elbow.activation(&Effort {
                group,
                agonist,
                direction,
                angle,
                range,
                shoulder_flexion: false,
            });
            let state = muscle
                .parameters
                .equilibrium(path.length, 0.0, activation)?;
            if agonist {
                stretch = state.norm_fiber_length;
            }
            moments[k] = lever * state.tendon_force;
            activations[k] = activation;
        }
        flexing += moments[0];
        extending += moments[1];
        if lever.abs() >= 5e-4 {
            println!(
                "{} {:.2} {:.1} {:.3} {:.2} {:.2} {:.2}",
                muscle.name,
                lever * 1e3,
                path.length * 1e3,
                stretch,
                moments[0],
                -moments[1],
                activations[1]
            );
        }
    }
    println!(
        "total flexion {flexing:.2} N·m, extension {:.2} N·m",
        -extending
    );
    Ok(())
}

fn relaxed(arm: &Arm, q: &DVector<f64>, elbow: usize) -> Result<(), Box<dyn Error>> {
    let angles: Vec<f64> = (3..=10).map(|step| 10.0 * f64::from(step)).collect();
    let mut header = String::from("muscle");
    for angle in &angles {
        header.push_str(&format!(" {angle:.0}"));
    }
    println!("{header}  (relaxed moment N·m, positive flexes; then l/l0 at each angle)");
    let mut totals = vec![0.0; angles.len()];
    for muscle in arm.model.muscles() {
        let mut row = muscle.name.clone();
        let mut lengths = String::new();
        let mut largest: f64 = 0.0;
        for (k, angle) in angles.iter().enumerate() {
            let mut pose = q.clone();
            pose[elbow] = angle.to_radians();
            let path = muscle.path.state(arm.model.skeleton(), &pose)?;
            let lever = path.moment_arms[elbow];
            largest = largest.max(lever.abs());
            let (tension, stretch) = match muscle.parameters.equilibrium(path.length, 0.0, 0.0) {
                Ok(state) => (state.tendon_force, state.norm_fiber_length),
                Err(biomech::muscle::unit::MuscleError::TooShort { .. }) => (0.0, 0.0),
                Err(error) => return Err(format!("{}: {error}", muscle.name).into()),
            };
            totals[k] += lever * tension;
            row.push_str(&format!(" {:.3}", lever * tension));
            lengths.push_str(&format!(" {stretch:.3}"));
        }
        if largest >= 5e-4 {
            println!("{row} |{lengths}");
        }
    }
    let mut row = String::from("total");
    for total in totals {
        row.push_str(&format!(" {total:.3}"));
    }
    println!("{row}");
    Ok(())
}
