//! The internal stress of the tissue elbow's bodies under refinement of the
//! lattice: one static state (the atlas pose, the flexors at 0.3
//! activation, the others at rest) solved on each lattice spacing named in
//! `TISSUE_SPACINGS` (metres, comma-separated; default 8 and 6 mm), and the
//! stress summaries of `biomech_arm::tissue_stress` printed for each. Q1/P0
//! bricks with stiff fibres can lock along the fibres (`karabelas2022`), so
//! fibre stress is trusted only as far as it holds still under refinement
//! (r12c §4.3).
//!
//! ```text
//! cargo test --profile measure --features biomech/parallel -p biomech_arm \
//!     --test tissue_stress -- --ignored --nocapture
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::time::Instant;

use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{BodySettings, Contact, MuscleContact, SolveSettings};
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::{ElbowSettings, TissueElbow};
use biomech_arm::tissue_stress::StressRecorder;
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::DVector;

/// The flexors activated in the static state, and their activation.
const FLEXORS: [&str; 4] = [
    "biceps_long",
    "biceps_short",
    "brachialis",
    "brachioradialis",
];
const FLEXOR_ACTIVATION: f64 = 0.3;

#[test]
#[ignore = "a measurement that takes several minutes per spacing"]
fn measure_stress_under_refinement() -> TestResult {
    let spacings: Vec<f64> = std::env::var("TISSUE_SPACINGS")
        .unwrap_or_else(|_| "0.008,0.006".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let tissue = TissueDefinition::atlas()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    for spacing in spacings {
        let started = Instant::now();
        let mut elbow = TissueElbow::new(
            &definition,
            &tissue,
            &Contact {
                bones: true,
                muscles: MuscleContact::Near,
            },
            &BodySettings::with_spacing(spacing),
            &SolveSettings::default(),
            ElbowSettings::default(),
        )?;
        elbow.start()?;
        let activations: Vec<f64> = elbow
            .bodies
            .bodies
            .iter()
            .map(|body| {
                if FLEXORS.contains(&body.name.as_str()) {
                    FLEXOR_ACTIVATION
                } else {
                    elbow.activations[0].min(0.02)
                }
            })
            .collect();
        let angle = elbow.q;
        elbow.bring(angle, &activations, 0.01)?;
        let recorder = StressRecorder::new(&elbow.bodies)?;
        let frame = recorder.frame(
            &elbow.bodies,
            elbow.model.skeleton(),
            &DVector::from_element(1, elbow.q),
            &elbow.activations,
        )?;
        let cubes: usize = elbow.bodies.bodies.iter().map(|b| b.facts.cubes).sum();
        println!(
            "\nspacing {:.1} mm: {cubes} cubes, elbow {:.1}°, {:.0} s",
            spacing * 1e3,
            elbow.q.to_degrees(),
            started.elapsed().as_secs_f64()
        );
        println!(
            "| body | activation | nominal active fibre stress mean / p95 (kPa) | tendon nominal \
             mean / p95 (kPa) | pressure p05 / p95 (kPa) | contact bone p95 / max (kPa) | \
             ZZ relative | checkerboard RMS (kPa) |\n|---|---|---|---|---|---|---|---|"
        );
        for (body, stress) in elbow.bodies.bodies.iter().zip(&frame) {
            let s = &stress.summary;
            println!(
                "| {} | {:.3} | {:.1} / {:.1} | {:.0} / {:.0} | {:.1} / {:.1} | {:.1} / {:.1} | \
                 {:.3} | {:.2} |",
                body.name,
                s.activation,
                s.muscle_nominal_active_mean * 1e-3,
                s.muscle_nominal_active_p95 * 1e-3,
                s.tendon_nominal_mean * 1e-3,
                s.tendon_nominal_p95 * 1e-3,
                s.pressure_p05 * 1e-3,
                s.pressure_p95 * 1e-3,
                s.contact_bone_p95 * 1e-3,
                s.contact_bone_max * 1e-3,
                s.zz_relative,
                s.checkerboard_rms * 1e-3
            );
        }
    }
    Ok(())
}
