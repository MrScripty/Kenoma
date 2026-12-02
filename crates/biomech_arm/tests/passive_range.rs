//! Passive round M2: the poses of the committed recording that take a line
//! muscle beyond the length its passive curve was measured at
//! (`biomech_arm::passive_range`; `persad2021` measured to a normalised
//! fibre length of 1.344).
//!
//! The decision after R43a is to flag, not to fit: a muscle beyond the
//! measured range carries a passive force the curve extrapolates, so each
//! one is named, with the pose and its l, wherever a test or recording
//! reaches it. Nothing here is asserted against a measurement.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::path::Path;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::passive_range::{self, BeyondMeasured};
use biomech_arm::tissue_arm::held_line_definition;
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::held_except;
use biomech_arm::tissue_recording::Recording;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::TestResult;
use nalgebra::DVector;

/// The line model a tissue run carries beside its bodies, holding `load`
/// kilograms (as `bone_strain.rs` builds it), moving the coordinates
/// `moving` (the recording's: the elbow, and since tissue round 23 the
/// forearm's rotation when the run turned it).
fn line_model(load: f64, moving: &[String]) -> Result<Arm, Box<dyn Error>> {
    let tissue = TissueDefinition::atlas()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    Ok(Arm::assemble(
        held_line_definition(
            &definition,
            &tissue,
            &names,
            &held_except(moving),
            load,
            common::hand::hand(),
        )?,
        Tendon::Rigid,
    )?)
}

/// One muscle's passage beyond the measured range over a run: the frames
/// it spans and its longest state, with that frame's time and elbow angle.
struct Passage {
    first: f64,
    last: f64,
    frames: usize,
    longest: BeyondMeasured,
    at: (f64, f64),
}

#[test]
fn the_recorded_curl_flags_every_muscle_beyond_the_measured_passive_range() -> TestResult {
    // The committed 2 kg tissue curl (`models/arm/recordings/elbow-curl.kenrun`),
    // frame by frame on its line model with the tendons at slack length, as
    // that model reckons its fibres.
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models/arm/recordings/elbow-curl.kenrun");
    let recording = Recording::from_bytes(&std::fs::read(path)?)?;
    let load = recording.header.load.as_ref().map_or(2.0, |l| l.mass);
    let arm = line_model(load, &recording.header.coordinates)?;
    let limit = passive_range::measured_to(&arm).ok_or("the curve has no measured range")?;
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let mut passages: Vec<(String, Passage)> = Vec::new();
    for frame in &recording.frames {
        let q = DVector::from_column_slice(&frame.q);
        let angle = q[elbow].to_degrees();
        for beyond in passive_range::beyond_measured(&arm, &q, Tendon::Rigid)? {
            match passages.iter_mut().find(|(name, _)| *name == beyond.muscle) {
                Some((_, passage)) => {
                    passage.last = frame.time;
                    passage.frames += 1;
                    if beyond.fibre_length > passage.longest.fibre_length {
                        passage.longest = beyond;
                        passage.at = (frame.time, angle);
                    }
                }
                None => passages.push((
                    beyond.muscle.clone(),
                    Passage {
                        first: frame.time,
                        last: frame.time,
                        frames: 1,
                        longest: beyond,
                        at: (frame.time, angle),
                    },
                )),
            }
        }
    }
    println!(
        "{} frames; {} muscle(s) beyond the measured l = {limit}",
        recording.frames.len(),
        passages.len()
    );
    for (name, passage) in &passages {
        println!(
            "{name}: {} frames, {:.2}–{:.2} s; longest:",
            passage.frames, passage.first, passage.last
        );
        println!(
            "{}",
            passive_range::flag(
                &passage.longest,
                &format!(
                    "the recorded 2 kg curl, {:.2} s, elbow {:.1}°",
                    passage.at.0, passage.at.1
                ),
                limit
            )
        );
    }
    Ok(())
}
