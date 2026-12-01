//! Own-mesh stage 6: a muscle's wraps on one span, pose by pose, to trace
//! where its path length jumps.
//!
//! ```text
//! cargo run --profile measure -p biomech_arm --example rim_probe -- \
//!     <arm.json> <muscle> <pronation deg> <elbow from deg> <elbow to deg> [step deg]
//! ```
//!
//! Every other coordinate is zero (the grasp at its reference). For each
//! elbow angle prints the path's length and, for each surface on the span
//! that holds surfaces, whether the path touches it, where it meets and
//! leaves it (the height along a cylinder's axis from its point and the
//! distance from the axis, mm) and the length on it.

#![allow(clippy::indexing_slicing)]

use std::error::Error;

use biomech::model::Tendon;
use biomech::wrap::{wrap_sequence, Obstacle};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [file, name, pronation, from, to, rest @ ..] = arguments.as_slice() else {
        return Err("usage: rim_probe <arm.json> <muscle> <pronation> <from> <to> [step]".into());
    };
    let arm = Arm::from_json(&std::fs::read_to_string(file)?, Tendon::Rigid)?;
    let (pronation, from, to): (f64, f64, f64) = (pronation.parse()?, from.parse()?, to.parse()?);
    let step: f64 = rest.first().map_or(Ok(0.02), |s| s.parse())?;
    let muscle = arm
        .model
        .muscles()
        .iter()
        .find(|m| &m.name == name)
        .ok_or("no such muscle")?;
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow_flexion")?;
    let turn = arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?;
    let mut base = DVector::zeros(arm.coordinates.len());
    if let Some(index) = arm.coordinate(biomech_arm::grasp::GRASP) {
        base[index] = arm.coordinates[index].reference;
    }
    let path = &muscle.path;
    // The span with the most surfaces.
    let span = (0..path.points().len() - 1)
        .max_by_key(|i| path.wraps().iter().filter(|w| w.after_point == *i).count())
        .ok_or("no span")?;
    let items: Vec<_> = path
        .wraps()
        .iter()
        .filter(|w| w.after_point == span)
        .collect();
    let steps = ((to - from) / step).round() as usize;
    for k in 0..=steps {
        let angle = from + step * k as f64;
        let mut q = base.clone();
        q[elbow] = angle.to_radians();
        q[turn] = pronation.to_radians();
        let length = path.state(arm.model.skeleton(), &q)?.length;
        let kinematics = arm.model.skeleton().kinematics(&q)?;
        let at = |i: usize| -> Result<Vector3<f64>, Box<dyn Error>> {
            let p = &path.points()[i];
            Ok(kinematics.point(p.link, &p.location)?)
        };
        let (p, s) = (at(span)?, at(span + 1)?);
        let mut obstacles = Vec::new();
        for item in &items {
            let rotation = *kinematics.rotation(item.link)?;
            obstacles.push(match item.obstacle {
                Obstacle::Cylinder {
                    point,
                    axis,
                    radius,
                    sense,
                } => Obstacle::Cylinder {
                    point: kinematics.point(item.link, &point)?,
                    axis: rotation * axis,
                    radius,
                    sense,
                },
                Obstacle::Spool {
                    point,
                    axis,
                    radius,
                    sense,
                    least_turn,
                    ends,
                    held,
                    rims,
                } => Obstacle::Spool {
                    point: kinematics.point(item.link, &point)?,
                    axis: rotation * axis,
                    radius,
                    sense,
                    least_turn,
                    ends,
                    held,
                    rims,
                },
                other => other,
            });
        }
        let found = wrap_sequence(&p, &s, &obstacles)?;
        let mut line = format!("{angle:7.2}° {:9.4} mm |", length * 1e3);
        for (obstacle, wrapped) in obstacles.iter().zip(&found) {
            let (point, axis) = match obstacle {
                Obstacle::Cylinder { point, axis, .. } | Obstacle::Spool { point, axis, .. } => {
                    (*point, *axis)
                }
                _ => (Vector3::zeros(), Vector3::z()),
            };
            let read = |x: &Vector3<f64>| {
                let r = x - point;
                let h = r.dot(&axis);
                (h * 1e3, (r - axis * h).norm() * 1e3)
            };
            match wrapped {
                None => line.push_str(" off |"),
                Some(w) => {
                    let (h1, d1) = read(&w.first);
                    let (h2, d2) = read(&w.second);
                    line.push_str(&format!(
                        " in h {h1:7.2} r {d1:5.2}, out h {h2:7.2} r {d2:5.2}, on {:6.2} |",
                        w.arc_length * 1e3
                    ));
                }
            }
        }
        // Where the path comes to the last surface from: the surface before
        // it, or the span's start, in the last surface's frame.
        let before = found[..found.len().saturating_sub(1)]
            .iter()
            .rev()
            .flatten()
            .next()
            .map_or(p, |w| w.second);
        let (hp, dp) = {
            let (point, axis) = match obstacles.last() {
                Some(Obstacle::Spool { point, axis, .. }) => (*point, *axis),
                _ => (Vector3::zeros(), Vector3::z()),
            };
            let r = before - point;
            let h = r.dot(&axis);
            (h * 1e3, (r - axis * h).norm() * 1e3)
        };
        line.push_str(&format!(" from h {hp:7.2} r {dp:6.2}"));
        println!("{line}");
    }
    Ok(())
}
