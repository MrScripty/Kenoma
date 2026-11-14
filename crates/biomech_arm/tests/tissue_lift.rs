//! The elbow moved by the tissue of its muscles: acceptance claim A8.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::time::Instant;

use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{BodySettings, SolveSettings};
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::{CurlPlan, ElbowSettings, TissueElbow};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;

fn number(name: &str, otherwise: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(otherwise)
}

#[test]
#[ignore = "probe"]
fn probe_cost() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let spacing = number("PROBE_SPACING", 0.008);
    let started = Instant::now();
    let mut elbow = TissueElbow::new(
        &definition,
        &tissue,
        &BodySettings {
            muscle_contact: number("PROBE_PAIRS", 1.0) > 0.5,
            contact_free_layers: number("PROBE_LAYERS", 1.0) as usize,
            ..BodySettings::with_spacing(spacing)
        },
        &SolveSettings {
            force_tolerance: number("PROBE_TOL", 1e-3),
            ..SolveSettings::default()
        },
        ElbowSettings::default(),
    )?;
    let nodes: usize = elbow
        .bodies
        .bodies
        .iter()
        .map(|body| body.facts.nodes)
        .sum();
    println!(
        "built {} bodies, {nodes} nodes, {} pairs in {:.1} s",
        elbow.bodies.bodies.len(),
        elbow.bodies.pairs.len(),
        started.elapsed().as_secs_f64()
    );
    let started = Instant::now();
    let (in_bone, in_muscle) = elbow.settle(number("PROBE_STAGES", 6.0) as usize)?;
    println!(
        "settled: overlap {:.2} mm with bone, {:.2} mm between muscles; {:.1} s",
        in_bone * 1e3,
        in_muscle * 1e3,
        started.elapsed().as_secs_f64()
    );
    let show = |label: &str, elbow: &TissueElbow, started: Instant| {
        if let Some(load) = &elbow.load {
            let solve = load.bodies[0].solve;
            println!(
                "{label}: {} its ({} positive), residual {:.1e}, moment {:.3} N·m, deepest {:.2} / {:.2} mm, {:.2} s",
                solve.iterations,
                solve.positive_steps,
                solve.residual,
                load.joint_forces[0],
                load.deepest_in_obstacle * 1e3,
                load.deepest_in_body * 1e3,
                started.elapsed().as_secs_f64()
            );
        }
    };
    let resting = elbow.activations.clone();
    let plan = CurlPlan::atlas_lift();
    let mut angle = elbow.q;
    while angle < plan.from {
        angle = (angle + 1.0_f64.to_radians()).min(plan.from);
        let started = Instant::now();
        elbow.place(angle, &resting, 0.01)?;
        show(
            &format!("angle {:.1}°", angle.to_degrees()),
            &elbow,
            started,
        );
    }
    let short = CurlPlan {
        lead_in: number("PROBE_LEAD", 0.05),
        duration: 1.0,
        hold: -0.95,
        ..plan
    };
    let started = Instant::now();
    let mut last = Instant::now();
    let samples = elbow.follow(&short, |sample, _| {
        println!(
            "t {:.3}: q {:.2}° target {:.2}°, moment {:.3} (line {:.3}), {} solves {} its, activations {:.3?}, {:.2} s",
            sample.time,
            sample.q.to_degrees(),
            sample.target.to_degrees(),
            sample.moment,
            sample.line_moment,
            sample.solves,
            sample.iterations,
            sample.activations,
            last.elapsed().as_secs_f64()
        );
        last = Instant::now();
        Ok(())
    })?;
    println!(
        "{} steps in {:.1} s",
        samples.len() - 1,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}
