//! Vessels round 3: the deep veins as compressible channels read from the
//! tissue elbow (`biomech_arm::veins`). One static state per flexor
//! activation named in `VEIN_ACTIVATIONS` (default 0.02, 0.3 and 0.6; the
//! other bodies at rest), the arm upright and hanging, on the lattice
//! spacing `TISSUE_SPACING` (default 8 mm); for each, every deep vein's
//! lumen volume against its resting supine volume, how many stations are
//! under half their area, and the transmural pressure range.
//!
//! The coupling reads the tissue and changes nothing in it, so the states
//! are those of `tests/tissue_stress.rs`.
//!
//! ```text
//! cargo test --profile measure --features biomech/parallel -p biomech_arm \
//!     --test veins -- --ignored --nocapture
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::time::Instant;

use biomech::vessel::hydrostatic::MMHG;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{BodySettings, Contact, MuscleContact, SolveSettings};
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::{ElbowSettings, TissueElbow};
use biomech_arm::tissue_stress::StressRecorder;
use biomech_arm::veins::{summary, VeinBinding, VeinSet};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::DVector;

const FLEXORS: [&str; 4] = [
    "biceps_long",
    "biceps_short",
    "brachialis",
    "brachioradialis",
];

#[test]
#[ignore = "a measurement that takes several minutes per state"]
fn measure_the_deep_veins_in_the_tissue_elbow() -> TestResult {
    // the staging measurement: it reads the veins whatever `veins=` says
    // (off by default until the coupling meets the measurements)
    println!(
        "veins setting in TISSUE_PATH: {:?}",
        common::solver::veins()?
    );
    let spacing: f64 = std::env::var("TISSUE_SPACING")
        .unwrap_or_else(|_| "0.008".into())
        .parse()?;
    let levels: Vec<f64> = std::env::var("VEIN_ACTIVATIONS")
        .unwrap_or_else(|_| "0.02,0.3,0.6".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let tissue = TissueDefinition::atlas()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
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
    let veins = VeinSet::atlas()?;
    // bound in the atlas pose, where the bodies are built
    let binding = VeinBinding::new(&veins, &elbow.bodies);
    let counts = binding.counts();
    println!(
        "\nspacing {:.1} mm; stations inside a body {}, against a body's wall {}, free {}",
        spacing * 1e3,
        counts.inside,
        counts.wall,
        counts.free
    );
    for (vein, readings) in veins.veins.iter().zip(&binding.readings) {
        let inside = readings
            .iter()
            .filter(|r| matches!(r, biomech_arm::veins::Reading::Inside { .. }))
            .count();
        let free = readings
            .iter()
            .filter(|r| matches!(r, biomech_arm::veins::Reading::Free))
            .count();
        println!(
            "  {}: {} stations, {inside} inside, {} against a wall, {free} free",
            vein.channel.name,
            readings.len(),
            readings.len() - inside - free
        );
    }
    println!("free of tissue (interstitial pressure only):");
    for line in summary(&veins, &veins.free()?) {
        println!("  {line}");
    }
    elbow.start()?;
    let recorder = StressRecorder::new(&elbow.bodies)?.with_lattice();
    for level in levels {
        let activations: Vec<f64> = elbow
            .bodies
            .bodies
            .iter()
            .map(|body| {
                if FLEXORS.contains(&body.name.as_str()) {
                    level
                } else {
                    elbow.activations[0].min(0.02)
                }
            })
            .collect();
        let angle = elbow.q;
        elbow.bring(angle, &activations, 0.01)?;
        let frame = recorder.frame(
            &elbow.bodies,
            elbow.model.skeleton(),
            &DVector::from_element(1, elbow.q),
            &elbow.activations,
        )?;
        let (_, outside) = binding.read(&veins, &elbow.bodies, &frame)?;
        let states = binding.states(&veins, &elbow.bodies, &frame)?;
        println!(
            "\nflexors at {level:.2}, elbow {:.1}°, {:.0} s:",
            elbow.q.to_degrees(),
            started.elapsed().as_secs_f64()
        );
        for ((line, out), readings) in summary(&veins, &states)
            .iter()
            .zip(&outside)
            .zip(&binding.readings)
        {
            let lo = out.iter().copied().fold(f64::INFINITY, f64::min) / MMHG;
            let hi = out.iter().copied().fold(f64::NEG_INFINITY, f64::max) / MMHG;
            let mean = out.iter().sum::<f64>() / out.len().max(1) as f64 / MMHG;
            // the normal contact pressure the solver finds at the wall points
            // (the larger of bone and muscle contact), for comparison
            let contact: Vec<f64> = readings
                .iter()
                .filter_map(|r| match r {
                    biomech_arm::veins::Reading::Wall { points, .. } => Some(
                        points
                            .iter()
                            .map(|&(b, i)| {
                                let c = &frame[b].channels;
                                c[c.len() - 2][i].max(c[c.len() - 1][i])
                            })
                            .fold(0.0, f64::max),
                    ),
                    _ => None,
                })
                .collect();
            let contact_max = contact.iter().copied().fold(0.0, f64::max) / MMHG;
            let contact_mean = contact.iter().sum::<f64>() / contact.len().max(1) as f64 / MMHG;
            println!(
                "  {line}; outside {lo:.1} to {hi:.1} mmHg (mean {mean:.1}); wall contact \
                 pressure mean {contact_mean:.1}, largest {contact_max:.1} mmHg"
            );
        }
    }
    Ok(())
}
