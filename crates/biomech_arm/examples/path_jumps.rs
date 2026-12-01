//! Own-mesh stage 5: muscle paths whose length jumps along the whole-arm
//! run's planned motion, read from any arm definition.
//!
//! ```text
//! cargo run --profile measure -p biomech_arm --example path_jumps -- <arm.json> [step ms]
//! ```
//!
//! The motion is `atlas_shoulder.rs`'s held-kilogram run: from the pose
//! with every coordinate zero (the lumped grasp at its reference) to
//! shoulder flexion 50°, abduction 20°, rotation 20°, elbow 80°, pronation
//! 30°, wrist flexion −15° and deviation 5°, by a minimum-jerk path in
//! 1.5 s. Every muscle's path length is read at each step; a smooth path's
//! second difference over a 1 ms step is of the order of a nanometre, so a
//! second difference above a micrometre marks a jump (a wrap taken on or
//! off where the path's length is not smooth). Prints each muscle's
//! largest second differences above that, with the time and the pose.
//!
//! With `grid` in place of the step, it sweeps elbow flexion from 0 to 140°
//! in steps of 0.1° at every 10° of forearm rotation from −80° to +80°
//! (every other coordinate zero, the grasp at its reference) and prints,
//! for each muscle crossing the elbow, where its length jumps.

// Every index comes from the arm's own lookups, as in the crate's tests.
#![allow(clippy::indexing_slicing)]

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::Arm;
use nalgebra::DVector;

const TARGET: [(&str, f64); 7] = [
    ("shoulder_flexion", 50.0),
    ("shoulder_abduction", 20.0),
    ("shoulder_rotation", 20.0),
    ("elbow_flexion", 80.0),
    ("forearm_pronation", 30.0),
    ("wrist_flexion", -15.0),
    ("wrist_deviation", 5.0),
];
const DURATION: f64 = 1.5;
const JUMP: f64 = 1e-6;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [file, rest @ ..] = arguments.as_slice() else {
        return Err("usage: path_jumps <arm.json> [step ms]".into());
    };
    let arm = Arm::from_json(&std::fs::read_to_string(file)?, Tendon::Rigid)?;
    if rest.first().map(String::as_str) == Some("grid") {
        return grid(&arm);
    }
    let step = rest.first().map_or(Ok(1.0), |s| s.parse::<f64>())? * 1e-3;
    let mut from = DVector::zeros(arm.coordinates.len());
    if let Some(index) = arm.coordinate(biomech_arm::grasp::GRASP) {
        from[index] = arm.coordinates[index].reference;
    }
    let mut to = from.clone();
    for (name, degrees) in TARGET {
        let index = arm.coordinate(name).ok_or_else(|| format!("no {name}"))?;
        to[index] = degrees.to_radians();
    }
    let at = |t: f64| {
        let tau = (t / DURATION).clamp(0.0, 1.0);
        let s = 10.0 * tau.powi(3) - 15.0 * tau.powi(4) + 6.0 * tau.powi(5);
        &from + (&to - &from) * s
    };
    let muscles = arm.model.muscles();
    let steps = (DURATION / step).round() as usize;
    let mut lengths: Vec<Vec<Option<f64>>> = vec![Vec::with_capacity(steps + 1); muscles.len()];
    for k in 0..=steps {
        let q = at(k as f64 * step);
        for (m, muscle) in muscles.iter().enumerate() {
            lengths[m].push(
                muscle
                    .path
                    .state(arm.model.skeleton(), &q)
                    .ok()
                    .map(|s| s.length),
            );
        }
    }
    let mut any = false;
    for (m, muscle) in muscles.iter().enumerate() {
        let series = &lengths[m];
        let failed = series.iter().filter(|l| l.is_none()).count();
        let mut jumps: Vec<(f64, f64)> = Vec::new();
        for k in 1..steps {
            if let (Some(a), Some(b), Some(c)) = (series[k - 1], series[k], series[k + 1]) {
                let second = c - 2.0 * b + a;
                if second.abs() > JUMP {
                    jumps.push((k as f64 * step, second));
                }
            }
        }
        if failed > 0 || !jumps.is_empty() {
            any = true;
            jumps.sort_by(|x, y| y.1.abs().total_cmp(&x.1.abs()));
            let shown: Vec<String> = jumps
                .iter()
                .take(4)
                .map(|(t, s)| format!("{t:.3} s: {:+.4} mm", s * 1e3))
                .collect();
            println!(
                "{}: {} jumps over {:.0} µm, {failed} poses with no path; largest {}",
                muscle.name,
                jumps.len(),
                JUMP * 1e6,
                shown.join(", ")
            );
        }
    }
    if !any {
        println!("no path jumps or fails along the motion");
    }
    // The pose at the worst time of the first jumping muscle, for reading.
    let mid = at(0.70);
    let names: Vec<String> = arm
        .coordinates
        .iter()
        .zip(mid.iter())
        .map(|(c, v)| format!("{} {:.1}°", c.name, v.to_degrees()))
        .collect();
    println!("pose at 0.70 s: {}", names.join(", "));
    Ok(())
}

/// The `grid` sweep: elbow flexion at each forearm rotation.
fn grid(arm: &Arm) -> Result<(), Box<dyn Error>> {
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow_flexion")?;
    let turn = arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?;
    let mut base = DVector::zeros(arm.coordinates.len());
    if let Some(index) = arm.coordinate(biomech_arm::grasp::GRASP) {
        base[index] = arm.coordinates[index].reference;
    }
    let muscles = arm.model.muscles();
    let mut any = false;
    for rotation in (-8..=8).map(|k| f64::from(k) * 10.0) {
        let lengths: Vec<Vec<Option<f64>>> = (0..=1400)
            .map(|k| {
                let mut q = base.clone();
                q[elbow] = (f64::from(k) * 0.1).to_radians();
                q[turn] = rotation.to_radians();
                muscles
                    .iter()
                    .map(|m| {
                        m.path
                            .state(arm.model.skeleton(), &q)
                            .ok()
                            .map(|s| s.length)
                    })
                    .collect()
            })
            .collect();
        for (m, muscle) in muscles.iter().enumerate() {
            let mut worst: Option<(f64, f64)> = None;
            let mut fails = 0;
            for k in 1..1400 {
                match (lengths[k - 1][m], lengths[k][m], lengths[k + 1][m]) {
                    (Some(a), Some(b), Some(c)) => {
                        let second = c - 2.0 * b + a;
                        if second.abs() > JUMP && worst.is_none_or(|(_, w)| second.abs() > w.abs())
                        {
                            worst = Some((k as f64 * 0.1, second));
                        }
                    }
                    _ => fails += 1,
                }
            }
            if worst.is_some() || fails > 0 {
                any = true;
                let shown = worst.map_or(String::new(), |(at, s)| {
                    format!("largest jump {:+.3} mm at elbow {at:.1}°", s * 1e3)
                });
                println!(
                    "forearm {rotation:+.0}°: {}: {shown}{}",
                    muscle.name,
                    if fails > 0 {
                        format!(" ({fails} poses with no path)")
                    } else {
                        String::new()
                    }
                );
            }
        }
    }
    if !any {
        println!("no path jumps or fails over the grid");
    }
    Ok(())
}
