//! Elbow round E1: where a muscle's path lies on the shaft of the radius,
//! so that the biceps's elbow lever can be traced to the point its line
//! leaves the bone.
//!
//! ```text
//! cargo run --profile measure -p biomech_arm --example shaft_path -- \
//!     <arm.json> <muscle> [name=degrees ...]
//! ```
//!
//! For elbow flexion 0 to 140° in steps of 10° (the other coordinates
//! zero but those named), prints the muscle's elbow moment arm and its
//! path's points from the last one above the elbow on, in the frame of the
//! muscle's radius-borne cylinder: the height along the cylinder's axis
//! from its point (mm), the distance from the axis (mm), and the bearing
//! about the axis (degrees) counted from the insertion's bearing, positive
//! in the cylinder's winding sense. `in` marks the direction from which
//! the path comes to the radius: the bearing of the first point beyond
//! the elbow, projected on the cylinder's cross-section.

#![allow(clippy::indexing_slicing)]

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::{ArmDefinition, Surface, WrapSense};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [file, muscle, rest @ ..] = arguments.as_slice() else {
        return Err("usage: shaft_path <arm.json> <muscle> [name=degrees ...]".into());
    };
    let text = std::fs::read_to_string(file)?;
    let definition: ArmDefinition = serde_json::from_str(&text)?;
    let arm = Arm::assemble(definition.clone(), Tendon::Rigid)?;
    let found = definition
        .muscles
        .iter()
        .find(|m| &m.name == muscle)
        .ok_or("no such muscle")?;
    let (point, axis, radius, sense) = found
        .wraps
        .iter()
        .find_map(|wrap| match &wrap.surface {
            Surface::Cylinder {
                point,
                axis,
                radius,
                sense,
                ..
            } if wrap.body == "radius" => Some((
                Vector3::from(*point),
                Vector3::from(*axis).normalize(),
                *radius,
                *sense,
            )),
            _ => None,
        })
        .ok_or("no cylinder on the radius")?;
    let body = arm.body("radius").ok_or("no radius")?;
    let (link, origin) = (body.link, body.reference_origin);
    let insertion = Vector3::from(found.points.last().ok_or("no points")?.at);
    let flat = |p: &Vector3<f64>| {
        let r = p - point;
        r - axis * r.dot(&axis)
    };
    let e1 = flat(&insertion).normalize();
    let sign = if matches!(sense, WrapSense::Negative) {
        -1.0
    } else {
        1.0
    };
    let e2 = axis.cross(&e1) * sign;
    let describe = |p: &Vector3<f64>| {
        let r = p - point;
        let f = flat(p);
        (
            r.dot(&axis) * 1e3,
            f.norm() * 1e3,
            f.dot(&e2).atan2(f.dot(&e1)).to_degrees(),
        )
    };
    println!(
        "cylinder radius {:.1} mm; insertion at height {:.1} mm, {:.1} mm from the axis",
        radius * 1e3,
        describe(&insertion).0,
        describe(&insertion).1
    );
    let mut q = DVector::zeros(arm.coordinates.len());
    if let Some(index) = arm.coordinate(biomech_arm::grasp::GRASP) {
        q[index] = arm.coordinates[index].reference;
    }
    for setting in rest {
        let (name, value) = setting.split_once('=').ok_or("name=degrees")?;
        let index = arm.coordinate(name).ok_or_else(|| format!("no {name}"))?;
        q[index] = value.parse::<f64>()?.to_radians();
    }
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let index = arm.muscle(muscle).ok_or("no muscle")?;
    // The elbow's flexion axis, carried by the humerus.
    let ulna = definition
        .bodies
        .iter()
        .find(|b| b.name == "ulna")
        .ok_or("no ulna")?;
    let flexion_axis = Vector3::from(ulna.joints[0].axis).normalize();
    let humerus = arm.body("humerus").ok_or("no humerus")?.link;
    for step in 0..=14 {
        let mut pose = q.clone();
        pose[elbow] = (10.0 * f64::from(step)).to_radians();
        let kinematics = arm.model.skeleton().kinematics(&pose)?;
        let (rotation, at) = (*kinematics.rotation(link)?, *kinematics.origin(link)?);
        let state = arm.model.muscles()[index]
            .path
            .state(arm.model.skeleton(), &pose)?;
        // World to the radius's frame, then to the definition's reference frame.
        let local: Vec<Vector3<f64>> = state
            .points
            .iter()
            .map(|p| rotation.transpose() * (p - at) + origin)
            .collect();
        let near: Vec<(f64, f64, f64)> = local
            .iter()
            .map(describe)
            .filter(|(h, _, _)| *h > -60.0 && *h < 400.0)
            .collect();
        // The flexion axis in the radius's frame: the bearing about the
        // cylinder's axis of the direction that flexion moves the forearm
        // towards (the forearm's front in the flexion plane).
        let carried = rotation.transpose() * kinematics.rotation(humerus)? * flexion_axis;
        let front = carried.cross(&axis);
        let front = front - axis * front.dot(&axis);
        let front_bearing = front.dot(&e2).atan2(front.dot(&e1)).to_degrees();
        let mut row = format!(
            "elbow {:>3}°: lever {:5.1} mm, front at {:4.0}° |",
            10 * step,
            state.moment_arms[elbow] * 1e3,
            front_bearing
        );
        for (h, d, b) in near.iter().rev().take(14).rev() {
            row.push_str(&format!(" ({h:.0}, {d:.1}, {b:.0})"));
        }
        println!("{row}");
        // The lever of each straight piece of the path about the flexion
        // axis (through the elbow's centre, carried by the humerus), as if
        // the tension acted along it at its distal end: the piece that
        // leaves the last surface above the radius sets the lever.
        let ulna_body = arm.body("ulna").ok_or("no ulna")?;
        let centre = kinematics.point(
            ulna_body.link,
            &(Vector3::from(ulna.joint_centre) - ulna_body.reference_origin),
        )?;
        let f_world = kinematics.rotation(humerus)? * flexion_axis;
        let mut pieces = String::from("   pieces (length mm: lever mm):");
        for pair in state.points.windows(2).rev().take(20) {
            let (p, s) = (pair[0], pair[1]);
            let along = p - s;
            if along.norm() < 2e-3 {
                continue;
            }
            let u = along.normalize();
            pieces.push_str(&format!(
                " ({:.0}: {:.1})",
                along.norm() * 1e3,
                f_world.dot(&(s - centre).cross(&u)) * 1e3
            ));
        }
        println!("{pieces}");
    }
    Ok(())
}
