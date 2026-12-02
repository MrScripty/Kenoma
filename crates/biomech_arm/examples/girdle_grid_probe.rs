//! Own-mesh stage 8: the grid of `atlas_shoulder`'s
//! `shoulder_fibre_lengths_with_the_moving_girdle` (six values of each of the
//! shoulder's three coordinates over their ranges, the girdle moving by the
//! rhythm) run on any arm file, with every pose in which a muscle's path
//! cannot be found reported instead of stopping at the first.
//!
//! ```text
//! cargo run --profile measure -p biomech_arm --example girdle_grid_probe -- <arm.json>
//! ```
//!
//! For each failing muscle and pose: the coordinates (degrees) and the
//! error; then, for that muscle, its wraps and the distance of each of its
//! points from each spherical wrap's centre in that pose (mm), so that the
//! point found inside can be named.

#![allow(clippy::indexing_slicing)]

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::{ArmDefinition, Surface};
use biomech_arm::{Arm, Girdle};
use nalgebra::{DVector, Vector3};

const SHOULDER: [&str; 18] = [
    "deltoid_clavicular",
    "deltoid_acromial",
    "deltoid_spinal",
    "supraspinatus",
    "infraspinatus_superior",
    "infraspinatus_inferior",
    "teres_minor",
    "subscapularis_superior",
    "subscapularis_middle",
    "subscapularis_inferior",
    "teres_major",
    "pectoralis_major_clavicular",
    "pectoralis_major_sternocostal",
    "pectoralis_major_abdominal",
    "coracobrachialis",
    "latissimus_dorsi_superior",
    "latissimus_dorsi_middle",
    "latissimus_dorsi_inferior",
];

fn main() -> Result<(), Box<dyn Error>> {
    let file = std::env::args()
        .nth(1)
        .ok_or("usage: girdle_grid_probe <arm.json>")?;
    let definition: ArmDefinition = serde_json::from_str(&std::fs::read_to_string(file)?)?;
    let arm = Arm::assemble_with(definition.clone(), Tendon::Rigid, Girdle::Rhythm)?;
    let names = [
        "shoulder_flexion",
        "shoulder_abduction",
        "shoulder_rotation",
    ];
    let indices: Vec<usize> = names
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no coordinate"))
        .collect::<Result<_, _>>()?;
    let mut failures = 0;
    for muscle in SHOULDER {
        let index = arm.muscle(muscle).ok_or("no muscle")?;
        let path = &arm.model.muscles()[index].path;
        let mut first: Option<DVector<f64>> = None;
        let mut count = 0;
        for f in 0..6 {
            for a in 0..6 {
                for r in 0..6 {
                    let mut q = DVector::zeros(arm.coordinates.len());
                    if let Some(g) = arm.coordinate(biomech_arm::grasp::GRASP) {
                        q[g] = arm.coordinates[g].reference;
                    }
                    for (k, step) in [f, a, r].into_iter().enumerate() {
                        let [low, high] = arm.coordinates[indices[k]].range;
                        q[indices[k]] = low + (high - low) * f64::from(step) / 5.0;
                    }
                    if let Err(error) = path.state(arm.model.skeleton(), &q) {
                        count += 1;
                        println!(
                            "{muscle}: flexion {:.0}°, abduction {:.0}°, rotation {:.0}°: {error}",
                            q[indices[0]].to_degrees(),
                            q[indices[1]].to_degrees(),
                            q[indices[2]].to_degrees()
                        );
                        if first.is_none() {
                            first = Some(q.clone());
                        }
                    }
                }
            }
        }
        failures += count;
        let Some(q) = first else { continue };
        // The muscle's wraps, and where its points lie from each sphere's
        // centre in the first failing pose.
        let found = definition
            .muscles
            .iter()
            .find(|m| m.name == muscle)
            .ok_or("no muscle definition")?;
        let kinematics = arm.model.skeleton().kinematics(&q)?;
        let world = |body: &str, at: &Vector3<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
            let b = arm.body(body).ok_or("no body")?;
            Ok(kinematics.rotation(b.link)? * (at - b.reference_origin)
                + kinematics.origin(b.link)?)
        };
        let mut wraps = found.wraps.clone();
        if let Some(girdle) = &definition.girdle {
            wraps.extend(girdle.wraps.iter().filter(|w| w.muscle == muscle).map(|w| {
                biomech_arm::definition::WrapDefinition {
                    after_point: w.after_point,
                    body: "scapula".into(),
                    surface: w.surface.clone(),
                }
            }));
        }
        for wrap in &wraps {
            let (centre, radius, kind) = match &wrap.surface {
                Surface::Sphere { centre, radius } => (Vector3::from(*centre), *radius, "sphere"),
                Surface::HeadAndNeck { centre, radius, .. } => {
                    (Vector3::from(*centre), *radius, "head and neck")
                }
                Surface::Cylinder {
                    point,
                    axis,
                    radius,
                    ends,
                    ..
                } => {
                    // The cylinder in this pose, and each point's distance
                    // from its axis and height along it.
                    let p0 = world(&wrap.body, &Vector3::from(*point))?;
                    let p1 = world(&wrap.body, &(Vector3::from(*point) + Vector3::from(*axis)))?;
                    let a = (p1 - p0).normalize();
                    println!(
                        "  cylinder on {} after point {}, radius {:.2} mm, ends {:?} mm; the points' \
                         distances from its axis and heights along it:",
                        wrap.body,
                        wrap.after_point,
                        radius * 1e3,
                        ends.map(|e| [e[0] * 1e3, e[1] * 1e3])
                    );
                    for (i, p) in found.points.iter().enumerate() {
                        let r = world(&p.body, &Vector3::from(p.at))? - p0;
                        let h = r.dot(&a);
                        println!(
                            "    point {i} on {}: {:.2} mm from the axis, {:.2} mm along it",
                            p.body,
                            (r - a * h).norm() * 1e3,
                            h * 1e3
                        );
                    }
                    continue;
                }
                _ => {
                    println!(
                        "  wrap on {} after point {} (not a sphere)",
                        wrap.body, wrap.after_point
                    );
                    continue;
                }
            };
            let c = world(&wrap.body, &centre).unwrap_or(centre);
            println!(
                "  {kind} on {} after point {}, radius {:.2} mm; the points' distances from its centre:",
                wrap.body,
                wrap.after_point,
                radius * 1e3
            );
            for (i, p) in found.points.iter().enumerate() {
                let w = world(&p.body, &Vector3::from(p.at))?;
                println!(
                    "    point {i} on {}: {:.2} mm",
                    p.body,
                    (w - c).norm() * 1e3
                );
            }
        }
    }
    println!("{failures} failing poses");
    Ok(())
}
