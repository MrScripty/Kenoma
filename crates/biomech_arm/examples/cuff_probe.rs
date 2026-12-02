//! Own-mesh stage 8: where a shoulder muscle's path runs about the head of
//! the humerus, so that a lever of the wrong sign can be traced to the
//! surface the path wraps (or fails to wrap).
//!
//! ```text
//! cargo run --profile measure -p biomech_arm --example cuff_probe -- \
//!     <arm.json> <muscle>[,<muscle>...] [name=degrees ...]
//! ```
//!
//! In the pose given (every other coordinate zero, the grasp at its
//! reference), prints each muscle's wraps on the humerus, its path's points
//! in the humerus's frame as it is at rest (mm from the first humeral
//! wrap's centre, or from the shoulder's joint centre), each point's
//! distance from that centre, and the muscle's levers about the shoulder's
//! three coordinates (mm; flexion, abduction and rotation as the model
//! names them).

#![allow(clippy::indexing_slicing)]

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::{ArmDefinition, Surface};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [file, muscles, rest @ ..] = arguments.as_slice() else {
        return Err(
            "usage: cuff_probe <arm.json> <muscle>[,<muscle>...] [name=degrees ...]".into(),
        );
    };
    let text = std::fs::read_to_string(file)?;
    let definition: ArmDefinition = serde_json::from_str(&text)?;
    let arm = Arm::assemble(definition.clone(), Tendon::Rigid)?;
    let mut q = DVector::zeros(arm.coordinates.len());
    if let Some(index) = arm.coordinate(biomech_arm::grasp::GRASP) {
        q[index] = arm.coordinates[index].reference;
    }
    for setting in rest {
        let (name, value) = setting.split_once('=').ok_or("name=degrees")?;
        let index = arm.coordinate(name).ok_or_else(|| format!("no {name}"))?;
        q[index] = value.parse::<f64>()?.to_radians();
    }
    let humerus = arm.body("humerus").ok_or("no humerus")?;
    let (link, origin) = (humerus.link, humerus.reference_origin);
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    let (rotation, at) = (*kinematics.rotation(link)?, *kinematics.origin(link)?);
    let joint = definition
        .bodies
        .iter()
        .find(|b| b.name == "humerus")
        .map(|b| Vector3::from(b.joint_centre))
        .ok_or("no shoulder joint")?;
    let coordinates: Vec<(String, usize)> = arm
        .coordinates
        .iter()
        .enumerate()
        .filter(|(_, c)| c.name.starts_with("shoulder_"))
        .map(|(i, c)| (c.name.clone(), i))
        .collect();
    println!("pose: {}", rest.join(", "));
    for name in muscles.split(',') {
        let found = definition
            .muscles
            .iter()
            .find(|m| m.name == name)
            .ok_or_else(|| format!("no muscle {name}"))?;
        let mut centre = joint;
        println!("{name}:");
        for wrap in found.wraps.iter().filter(|w| w.body == "humerus") {
            match &wrap.surface {
                Surface::Sphere { centre: c, radius } => {
                    centre = Vector3::from(*c);
                    println!(
                        "  sphere r {:.2} mm, after point {}",
                        radius * 1e3,
                        wrap.after_point
                    );
                }
                Surface::HeadAndNeck {
                    centre: c,
                    radius,
                    neck_radius,
                    ..
                } => {
                    centre = Vector3::from(*c);
                    println!(
                        "  head and neck r {:.2} mm, neck {:.2} mm, after point {}",
                        radius * 1e3,
                        neck_radius * 1e3,
                        wrap.after_point
                    );
                }
                other => println!("  {:?}", std::mem::discriminant(other)),
            }
        }
        println!(
            "  centre from the joint centre: {:.2} mm",
            (centre - joint).norm() * 1e3
        );
        for (i, p) in found.points.iter().enumerate() {
            let r = Vector3::from(p.at) - centre;
            println!(
                "  point {i} on {}: ({:.1}, {:.1}, {:.1}) mm, {:.2} mm from the centre",
                p.body,
                r.x * 1e3,
                r.y * 1e3,
                r.z * 1e3,
                r.norm() * 1e3
            );
        }
        let index = arm.muscle(name).ok_or("no muscle")?;
        let state = arm.model.muscles()[index]
            .path
            .state(arm.model.skeleton(), &q)?;
        // World to the humerus's frame as it is at rest.
        let local = |p: &Vector3<f64>| rotation.transpose() * (p - at) + origin - centre;
        let least = state
            .points
            .iter()
            .map(|p| local(p).norm())
            .fold(f64::INFINITY, f64::min);
        println!(
            "  length {:.2} mm; {} drawn points; nearest the centre {:.2} mm",
            state.length * 1e3,
            state.points.len(),
            least * 1e3
        );
        for p in &state.points {
            let r = local(p);
            println!(
                "    ({:.1}, {:.1}, {:.1}) |{:.1}|",
                r.x * 1e3,
                r.y * 1e3,
                r.z * 1e3,
                r.norm() * 1e3
            );
        }
        let levers: Vec<String> = coordinates
            .iter()
            .map(|(c, i)| format!("{c} {:.1}", state.moment_arms[*i] * 1e3))
            .collect();
        println!("  levers (mm): {}", levers.join(", "));
    }
    Ok(())
}
