//! The elbow moved by the tissue of its muscles: acceptance claim A8.
//!
//! The two measurements are the ignored tests. Run them optimised and with
//! several threads (`cargo measure`, an alias in `.cargo/config.toml`; the
//! results are the same bit for bit as with `cargo test`):
//!
//! ```text
//! cargo measure -p biomech_arm --test tissue_lift -- --ignored --nocapture measure
//! ```
//!
//! The lattice spacing is 8 mm unless the environment variable
//! `TISSUE_SPACING` gives another (in metres). The curl writes its
//! recording to `models/arm/recordings/elbow-curl.kenrun`, or to the file
//! `TISSUE_RECORDING_OUT` names (a run to compare with the recording).
//!
//! # Muscle against muscle
//!
//! The bodies are kept out of the bones and out of each other: every two
//! bodies whose surfaces come within a cube of each other in the atlas pose
//! (20 pairs on 8 mm cubes) are kept apart against each other's deformed
//! triangles, each point held against a plane taken at the start of each
//! solve and again after each update of its pressure
//! (`biomech::tissue::mesh_contact`), with the penalty of
//! `biomech_arm::tissue_arm::pair_penalty`. How far any two surfaces then
//! overlap is measured independently and printed. Without it (as in the
//! seventh round) the surfaces overlapped up to 17.9 mm, the short head of
//! biceps in the long head next to where it is tied into it, already
//! 13.3 mm at the start of the curl (`measure_where_the_recorded_bodies_overlap`
//! on that round's recording). `TISSUE_PAIRS=0` leaves the muscles free of
//! each other again, `2` keeps only the flexor pairs and `3` the flexor and
//! triceps pairs apart; `TISSUE_CONTACT=surface` uses the reconstructed
//! surfaces of `biomech::tissue::surface_contact` instead of the triangles.
//! `TISSUE_TRACE` prints a line after every search of the tissue.
//!
//! `TISSUE_STRESS_OUT` names a file to which the curl also writes the
//! internal stress of every body at every recorded frame
//! (`biomech_arm::tissue_stress`), and prints a summary of it; the stress is
//! computed from the shapes found and changes nothing in the run. Off unless
//! named.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::path::Path;
use std::time::Instant;

use biomech::model::{Energy, Tendon};
use biomech::task::Target;
use biomech::tissue::coupled::TissuePath;
use biomech::tissue::overlap::DeformedSurface;
use biomech_arm::bone_strain::{recording_states, BoneRange, BoneTexts};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::grasp::{Hold, GRASP};
use biomech_arm::tissue_arm::{
    forearm_line_muscles, grasped_line_definition, held_line_definition, BodySettings, Contact,
    CubeDeformation, MuscleContact, SolveSettings, DISTORTED, NEAR_INVERTED,
};
use biomech_arm::tissue_elbow::{
    line_curl, CurlPlan, ElbowSample, ElbowSettings, Forearm, ForearmSample, LineMuscles,
    LineSample, TissueElbow, Wrist, HELD_JOINTS,
};
use biomech_arm::tissue_mass::TissueMass;
use biomech_arm::tissue_recording::{
    Frame, RecordedBody, RecordedLoad, Recording, RecordingHeader, RunIdentity,
};
use biomech_arm::tissue_stress::{
    BodyStress, BrickLattice, StressBody, StressRecorder, StressRecording,
};
use biomech_arm::Arm;
use common::TestResult;
use nalgebra::{DVector, Vector3};

/// The muscles on the front of the upper arm that lie on each other: the
/// pairs kept out of each other when `TISSUE_PAIRS` is 2.
const FLEXOR_PAIRS: [(&str, &str); 3] = [
    ("biceps_long", "biceps_short"),
    ("biceps_long", "brachialis"),
    ("biceps_short", "brachialis"),
];

/// The pairs kept out of each other in the measurements: the flexors on
/// the front of the upper arm and the three heads of triceps behind it.
const PAIRS: [(&str, &str); 6] = [
    ("biceps_long", "biceps_short"),
    ("biceps_long", "brachialis"),
    ("biceps_short", "brachialis"),
    ("triceps_long", "triceps_lateral"),
    ("triceps_long", "triceps_medial"),
    ("triceps_lateral", "triceps_medial"),
];

/// Seconds between recorded frames: twenty a second.
const FRAME_INTERVAL: f64 = 0.05;

/// Deepest penetration of a contact point into bone or into another muscle
/// that is accepted, in metres (see `tissue_muscles.rs`).
const PENETRATION_TOLERANCE: f64 = 0.001;

fn number(name: &str, otherwise: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(otherwise)
}

/// Peak resident memory of this process so far, in megabytes (Linux only;
/// zero elsewhere).
fn peak_memory_megabytes() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("VmHWM:"))
                .and_then(|line| line.split_whitespace().nth(1)?.parse::<f64>().ok())
        })
        .map_or(0.0, |kilobytes| kilobytes / 1024.0)
}

/// The tissue elbow with its bodies (the elbow's nine and, since tissue round
/// 24, extensor carpi radialis brevis), kept out of the bones; see the top
/// of the file for muscle against muscle.
fn build(load: f64) -> Result<TissueElbow, Box<dyn Error>> {
    build_as(load, None)
}

/// As [`build`], with the filler on or off whatever `TISSUE_FILLER` says
/// when `filler` gives it.
fn build_as(load: f64, filler: Option<bool>) -> Result<TissueElbow, Box<dyn Error>> {
    // The committed model, the variant `KENOMA_VARIANT` names
    // (`common::variant`), or the surfaces `TISSUE_PATH` names.
    let tissue = common::variant::tissue()?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    println!("model: {}", common::variant::name());
    // Every neighbouring pair of muscles is kept apart unless
    // `TISSUE_PAIRS` says otherwise (0: none).
    let muscles = match number("TISSUE_PAIRS", 1.0) as usize {
        0 => MuscleContact::None,
        1 => MuscleContact::Near,
        2 => MuscleContact::Between(&FLEXOR_PAIRS),
        _ => MuscleContact::Between(&PAIRS),
    };
    let mut elbow = TissueElbow::new(
        &definition,
        &tissue,
        &Contact {
            bones: true,
            muscles,
        },
        &{
            let mut settings = BodySettings::with_spacing(number("TISSUE_SPACING", 0.008));
            // `TISSUE_FIBRES=line` builds the fibres from origin to insertion
            // as before the internal tendons; `own` gives the fibres onto
            // them their own path's length as their resting length.
            match std::env::var("TISSUE_FIBRES").as_deref() {
                Ok("line") => settings.internal_tendons = false,
                Ok("own") => settings.own_fibre_lengths = true,
                _ => {}
            }
            settings.bind_by_area = common::bind_by_area(settings.bind_by_area);
            (settings.bind_reach, settings.bind_reach_everywhere) =
                common::bind_reach(settings.bind_reach);
            // Tissue round 18: `TISSUE_FASCIA` builds the fascia's membranes.
            settings.fascia = common::fascia(settings.fascia)?;
            // Soft-tissue round ST1: `TISSUE_FILLER=on|off`.
            settings.filler = match filler {
                Some(on) => on,
                None => common::filler(settings.filler)?,
            };
            // Lane S1: `TISSUE_VOLUME=aggregate|cube`.
            settings.aggregate_volume = common::aggregate_volume(settings.aggregate_volume)?;
            // Tissue round T26: `TISSUE_TENDON_FORCE=whole|inserted`.
            settings.internal_tendon_force =
                common::internal_tendon_force(settings.internal_tendon_force)?;
            // Tissue round T27:
            // `TISSUE_TENDON_LAW=force|measured|measured-internal`.
            settings.tendon_law = common::tendon_law(settings.tendon_law)?;
            settings.min_fill = common::min_fill(settings.min_fill)?;
            // Lane F1: `TISSUE_FILL=exact|sampled`.
            settings.fill = common::fill(settings.fill)?;
            // Soft-tissue rounds ST2/ST3: `TISSUE_SOFT=skin|pads|all|none`.
            settings.soft = common::soft(settings.soft)?;
            // Tissue rounds T29 and T30: `TISSUE_ORIGIN_REACH=fleshy|all|off`,
            // `TISSUE_INSERTION=anchor|nodes`, `TISSUE_ANCHOR_STIFFNESS`.
            settings.bind_reach_origins = common::bind_reach_origins(settings.bind_reach_origins)?;
            settings.anchored_insertions =
                common::anchored_insertions(settings.anchored_insertions)?;
            settings.anchor_stiffness = common::anchor_stiffness(settings.anchor_stiffness)?;
            settings
        },
        &SolveSettings {
            // Round P20: `TISSUE_PATH=force-tolerance=F` (newtons).
            force_tolerance: common::solver::force_tolerance()?
                .unwrap_or(SolveSettings::default().force_tolerance),
            // `TISSUE_CONTACT=mesh` keeps paired muscles apart against each
            // other's triangles, `surface` against the reconstructed
            // surfaces.
            pair_mesh_reach: match std::env::var("TISSUE_CONTACT").as_deref() {
                Ok("mesh") => Some(number("TISSUE_REACH", 1.0)),
                Ok("surface") => None,
                _ => SolveSettings::default().pair_mesh_reach,
            },
            // `TISSUE_PAIR_PENALTY` (pascals per metre) gives the contact
            // between muscles another penalty than its rule.
            pair_stiffness: std::env::var("TISSUE_PAIR_PENALTY")
                .ok()
                .and_then(|text| text.parse().ok()),
            ..SolveSettings::default()
        },
        ElbowSettings {
            load,
            // `KENOMA_HAND=welded` holds the weight fixed to the hand, as
            // before grasp round 2.
            hold: common::hand::hand(),
            // `TISSUE_STEP` (seconds) tries another step of skeleton and
            // tissue together than the 5 ms of the measurements.
            time_step: number("TISSUE_STEP", ElbowSettings::default().time_step),
            // `TISSUE_CORRECTION=0` runs the controller without its estimate
            // of the model's error.
            model_error_time: if number("TISSUE_CORRECTION", 1.0) > 0.5 {
                ElbowSettings::default().model_error_time
            } else {
                None
            },
            // `TISSUE_STEP_CONTROL=tolerance,rung` lets the steps grow
            // (round P3; `biomech_arm::tissue_elbow::StepControl`).
            step_control: common::solver::step_control()?,
            // Tissue round 15: the forearm's muscles without bodies as line
            // muscles beside them; `TISSUE_PATH=line-muscles=omit` leaves
            // them out, as before.
            line_muscles: common::solver::line_muscles()?,
            // Tissue round 16: `TISSUE_PATH=wrist=balanced` frees the
            // wrist in the controller's model, `wrist=held` holds it.
            wrist: common::solver::wrist()?,
            forearm: common::solver::forearm()?,
            ..ElbowSettings::default()
        },
    )?;
    // `TISSUE_TRACE` prints a line after each search of the tissue.
    if std::env::var("TISSUE_TRACE").is_ok() {
        elbow.bodies.tissue.trace = Some(|line| println!("TRACE {line}"));
    }
    elbow.bodies.tissue.path = path()?;
    // The tissue's own weight and inertia, when `TISSUE_PATH` names them.
    let mass = tissue_mass()?;
    for share in elbow.give_tissue_mass(&mass)? {
        println!(
            "tissue mass in the {}: {:.4} kg (segment {:.4} kg), centre ({:.1}, {:.1}, {:.1}) mm \
             in its frame",
            share.segment,
            share.part.mass,
            share.segment_mass,
            share.part.com.x * 1e3,
            share.part.com.y * 1e3,
            share.part.com.z * 1e3
        );
    }
    // The tissue's damping and energy ledger, when `TISSUE_PATH` names them.
    elbow.give_tissue_damping(&common::solver::tissue_damping()?)?;
    // The cap on what an energy stop may leave unbalanced (round P17).
    elbow.balance_cap = common::solver::balance_cap()?;
    Ok(elbow)
}

/// The tissue's weight and inertia named in `TISSUE_PATH`
/// ([`common::solver::tissue_mass`]).
fn tissue_mass() -> Result<TissueMass, Box<dyn Error>> {
    common::solver::tissue_mass()
}

/// The curl's plan: the claim's, or with `TISSUE_MOVE`, `TISSUE_LEAD_IN`
/// and `TISSUE_HOLD` (seconds) a faster or slower one over the same angles.
fn plan() -> CurlPlan {
    let claim = CurlPlan::atlas_lift();
    CurlPlan {
        lead_in: number("TISSUE_LEAD_IN", claim.lead_in),
        duration: number("TISSUE_MOVE", claim.duration),
        hold: number("TISSUE_HOLD", claim.hold),
        ..claim
    }
}

/// The ways of reaching the tissue's balance that change its path, named in
/// `TISSUE_PATH` ([`common::solver::tissue_path`]).
fn path() -> Result<TissuePath, Box<dyn Error>> {
    common::solver::tissue_path()
}

/// The line model the tissue elbow is compared with: the muscles that have
/// bodies (ten since tissue round 24), on the same skeleton with the same weight.
fn line_model(load: f64) -> Result<Arm, Box<dyn Error>> {
    line_model_moving(load, &["elbow_flexion"])
}

/// Tissue round 23: [`line_model`] with the coordinates `moving` free (the
/// elbow, and the forearm's rotation when the run turned it): the line model
/// of a recording, whose coordinates it must have.
fn line_model_moving<S: AsRef<str>>(load: f64, moving: &[S]) -> Result<Arm, Box<dyn Error>> {
    // With the staged forearm bodies of `TISSUE_FOREARM` (tissue round 20:
    // the bone-strain budget applies each recorded body's pull along its
    // line muscle, so a staged body needs its line here too).
    let tissue = common::solver::staged_forearm(common::variant::atlas_tissue()?)?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let definition = held_line_definition(
        &definition,
        &tissue,
        &names,
        &biomech_arm::tissue_elbow::held_except(moving),
        load,
        common::hand::hand(),
    )?;
    Ok(Arm::assemble(definition, Tendon::Rigid)?)
}

#[test]
fn the_line_model_of_the_nine_muscles_curls_the_weight() -> TestResult {
    // What the tissue elbow is compared with: the nine line muscles that
    // have bodies raise 2 kg from 20° to 110° along the target, and their
    // fibres' work less the damping loss is the gain in the model's energy.
    // (The same plan as `atlas_lift.rs`, which uses every muscle.)
    //
    // The model's energy is its own account (`Model::energy`), not the
    // skeleton's kinetic and gravitational energy alone: an account of the
    // skeleton alone leaves out the elastic energy of passively stretched
    // fibres, and does not close. At 20° the flexors are stretched
    // (brachioradialis at 1.38 of its optimal length) and hold 2.41 J; at
    // 110° 0.82 J. The 1.58 J they give up as the elbow bends is the
    // difference between the skeleton's gain (10.54 J) and the fibres' work
    // less the damping loss (8.96 J). The tendons are rigid and the model
    // has no ligaments, so those terms are zero.
    let arm = line_model(2.0)?;
    let settings = ElbowSettings::default();
    let model = arm
        .model
        .clone()
        .with_damping(DVector::from_element(1, settings.joint_damping))?;
    let plan = CurlPlan::atlas_lift();
    let samples = line_curl(&model, &plan, settings.tracking, 0.001, 5)?;
    let worst = samples
        .iter()
        .map(|sample| (sample.q - sample.target).abs())
        .fold(0.0, f64::max);
    let last = samples.last().ok_or("no samples")?;
    assert!(worst.to_degrees() < 2.0, "strayed {}°", worst.to_degrees());
    assert!((last.q - plan.to).abs().to_degrees() < 0.5);
    assert!(last.qd.abs() < 0.02);
    let energy = |sample: &LineSample| -> Result<Energy, Box<dyn Error>> {
        let state = model.pack(
            &DVector::from_element(1, sample.q),
            &DVector::from_element(1, sample.qd),
            &sample.activations,
            &[],
        )?;
        Ok(model.energy(&state)?)
    };
    let (before, after) = (energy(&samples[0])?, energy(last)?);
    let gained = after.total() - before.total();
    assert!(
        after.gravitational - before.gravitational > 2.0,
        "the weight was raised by only {} J",
        after.gravitational - before.gravitational
    );
    assert!(
        after.passive_fibre < before.passive_fibre,
        "passive fibres {} J before, {} J after",
        before.passive_fibre,
        after.passive_fibre
    );
    assert!(
        (gained - (last.fibre_work - last.damping_loss)).abs() < 1e-3 * last.fibre_work,
        "gained {gained} J, fibre work {} J, damping loss {} J",
        last.fibre_work,
        last.damping_loss
    );
    println!(
        "line model of the muscles with bodies: largest tracking error {:.3}°, fibre work {:.3} J, damping \
         loss {:.4} J, energy gained {gained:.3} J",
        worst.to_degrees(),
        last.fibre_work,
        last.damping_loss
    );
    Ok(())
}

#[test]
fn the_balanced_forearm_is_held_still_by_the_muscles_that_turn_it() -> TestResult {
    // Tissue round 22 (LS1's proposal). With the forearm's rotation free in
    // the controller's model as well as the wrist, the controller asks the
    // muscles to hold the forearm's rotation still too, at 20 and 110
    // degrees, within their strength; the flexors' shares change as LS1
    // found in the line controller at the curl's end posture.
    let tissue = common::variant::atlas_tissue()?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    let bodies: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let tracking = ElbowSettings::default().tracking;
    let controller = |forearm: Forearm| {
        LineMuscles::new(
            &definition,
            &tissue,
            &bodies,
            (2.0, Hold::Grasp),
            &biomech_arm::tissue_elbow::controller_held(Wrist::Balanced, forearm),
            0.2,
            0.02,
        )
    };
    let (held, balanced) = (controller(Forearm::Held)?, controller(Forearm::Balanced)?);
    assert_eq!(held.controller_arm.coordinates.len(), 4);
    assert_eq!(balanced.controller_arm.coordinates.len(), 5);
    let forearm = balanced
        .controller_arm
        .coordinate(Forearm::COORDINATE)
        .ok_or("no forearm coordinate")?;
    for degrees in [20.0_f64, 110.0] {
        let elbow = degrees.to_radians();
        let mut shares = Vec::new();
        for (name, lines) in [("held", &held), ("balanced", &balanced)] {
            let still = lines.target(&Target::hold(DVector::from_element(1, elbow)));
            let state = lines.controller_state(elbow, 0.0, &vec![0.02; bodies.len()])?;
            let command = lines
                .controller
                .track_ahead(&state, &still, &still, tracking)?;
            if name == "balanced" {
                assert!(
                    command.shortfall[forearm].abs() < 1e-6,
                    "forearm at {degrees}°: {} N·m beyond the muscles",
                    command.shortfall[forearm]
                );
            }
            let wanted = |muscle: &str| {
                lines
                    .controller_arm
                    .muscle(muscle)
                    .map_or(f64::NAN, |index| command.wanted_activations[index])
            };
            let (bl, ba, br) = (
                wanted("biceps_long"),
                wanted("brachialis"),
                wanted("brachioradialis"),
            );
            shares.push(format!(
                "{name}: BL {bl:.3}, BS {:.3}, BA {ba:.3}, BR {br:.3}, PT {:.3}, supinator {:.3}; \
                 BA/BL {:.2}, BR/BL {:.2}",
                wanted("biceps_short"),
                wanted("pronator_teres"),
                wanted("supinator"),
                ba / bl,
                br / bl
            ));
        }
        println!("{degrees}°, 2 kg held still: {}", shares.join(" | "));
    }
    Ok(())
}

#[test]
fn the_free_forearm_turns_in_the_skeleton_and_its_correction_acts_there_alone() -> TestResult {
    // Tissue round 23. With the forearm free (the default), the skeleton the
    // tissue moves has the elbow and the forearm's rotation, elbow first; the
    // line muscles beside the bodies turn it too; the controller is given
    // the rotation's actual state; and its correction for the model's error
    // about the rotation changes its wanted joint forces there alone, as the
    // elbow's does at the elbow.
    use biomech_arm::tissue_elbow::{controller_held, skeleton_held, HeldJoints};
    assert_eq!(ElbowSettings::default().forearm, Forearm::Free);
    assert_eq!(skeleton_held(Forearm::Balanced), HELD_JOINTS.to_vec());
    assert_eq!(skeleton_held(Forearm::Held), HELD_JOINTS.to_vec());
    let held = skeleton_held(Forearm::Free);
    assert!(!held.contains(&Forearm::COORDINATE));
    assert_eq!(held.len(), HELD_JOINTS.len() - 1);
    let tissue = common::variant::atlas_tissue()?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    let bodies: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let skeleton = Arm::assemble(
        held_line_definition(&definition, &tissue, &bodies, &held, 2.0, Hold::Grasp)?,
        Tendon::Rigid,
    )?;
    let names: Vec<&str> = skeleton
        .coordinates
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, ["elbow_flexion", Forearm::COORDINATE]);
    let lines = LineMuscles::with_skeleton(
        &definition,
        &tissue,
        &bodies,
        (2.0, Hold::Grasp),
        HeldJoints {
            controller: &controller_held(Wrist::Balanced, Forearm::Free),
            skeleton: &held,
        },
        0.2,
        0.02,
    )?;
    assert_eq!(lines.skeleton_elbow, 0);
    assert_eq!(lines.skeleton_forearm, Some(1));
    let forearm = lines
        .forearm
        .ok_or("no forearm's rotation in the controller")?;
    let tracking = ElbowSettings::default().tracking;
    let elbow = 60.0_f64.to_radians();
    let turned = Some([lines.reference[forearm] + 0.05, 0.1]);
    let activations = vec![0.02; bodies.len()];
    let plain = Target::hold(DVector::from_element(1, elbow));
    let wanted = |state: &DVector<f64>, target: &Target| -> Result<DVector<f64>, Box<dyn Error>> {
        Ok(lines
            .controller
            .track_ahead(state, &lines.target(&plain), target, tracking)?
            .wanted_joint_forces)
    };
    // Turned off its reference and turning, the controller asks for a moment
    // that brings it back: against the turn.
    let still = lines.controller_state(elbow, 0.0, &activations)?;
    let state = lines.controller_state_turned(elbow, 0.0, turned, &activations)?;
    let back = wanted(&state, &lines.target(&plain))?[forearm]
        - wanted(&still, &lines.target(&plain))?[forearm];
    println!("the controller's answer to the turned forearm: {back:+.4} N·m");
    assert!(
        back < 0.0,
        "the controller pushed the turned forearm on: {back} N·m"
    );
    let correction = -0.3;
    let change = wanted(
        &state,
        &lines.corrected_target_turned(&plain, elbow, turned, [0.0, correction])?,
    )? - wanted(&state, &lines.target(&plain))?;
    println!("the forearm correction's change of the wanted joint forces: {change:?}");
    for (index, value) in change.iter().enumerate() {
        let expected = if index == forearm { -correction } else { 0.0 };
        assert!(
            (value - expected).abs() < 1e-6,
            "coordinate {index}: {value} N·m against {expected}"
        );
    }
    Ok(())
}

#[test]
fn the_balanced_wrist_is_held_still_by_the_muscles_that_cross_it() -> TestResult {
    // Tissue round 16. With the wrist free in the controller's model, the
    // controller asks the muscles that cross the wrist to hold the hand and
    // the load still there, at 20 and 110 degrees, within their strength;
    // with the wrist held it has no wrist to balance.
    let tissue = common::variant::atlas_tissue()?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    let bodies: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let tracking = ElbowSettings::default().tracking;
    let held = LineMuscles::new(
        &definition,
        &tissue,
        &bodies,
        (2.0, Hold::Grasp),
        &Wrist::Held.controller_held(),
        0.2,
        0.02,
    )?;
    let lines = LineMuscles::new(
        &definition,
        &tissue,
        &bodies,
        (2.0, Hold::Grasp),
        &Wrist::Balanced.controller_held(),
        0.2,
        0.02,
    )?;
    assert_eq!(held.controller_arm.coordinates.len(), 2);
    assert_eq!(lines.controller_arm.coordinates.len(), 4);
    for degrees in [20.0_f64, 110.0] {
        let elbow = degrees.to_radians();
        let still = lines.target(&Target::hold(DVector::from_element(1, elbow)));
        let state = lines.controller_state(elbow, 0.0, &vec![0.02; bodies.len()])?;
        let command = lines
            .controller
            .track_ahead(&state, &still, &still, tracking)?;
        let mut wrist_line = Vec::new();
        for name in Wrist::COORDINATES {
            let index = lines
                .controller_arm
                .coordinate(name)
                .ok_or("no wrist coordinate")?;
            wrist_line.push(format!(
                "{name} {:+.3} N·m wanted, {:+.2e} beyond the muscles",
                command.wanted_joint_forces[index], command.shortfall[index]
            ));
            assert!(
                command.shortfall[index].abs() < 1e-6,
                "{name} at {degrees}°: {} N·m beyond the muscles",
                command.shortfall[index]
            );
        }
        let wanted = |name: &str| {
            lines
                .controller_arm
                .muscle(name)
                .map_or(f64::NAN, |index| command.wanted_activations[index])
        };
        println!(
            "{degrees}°: {}; ECRL {:.3}, ECRB {:.3}, ECU {:.3}, FCR {:.3}, FCU {:.3}, FDS {:.3}, \
             FDP {:.3}",
            wrist_line.join("; "),
            wanted("extensor_carpi_radialis_longus"),
            wanted("extensor_carpi_radialis_brevis"),
            wanted("extensor_carpi_ulnaris"),
            wanted("flexor_carpi_radialis"),
            wanted("flexor_carpi_ulnaris"),
            wanted("flexor_digitorum_superficialis"),
            wanted("flexor_digitorum_profundus"),
        );
    }
    // The correction for the model's error changes the wanted moment at the
    // elbow alone, not at the wrist or the grasp.
    let elbow = 60.0_f64.to_radians();
    let correction = -5.0;
    let state = lines.controller_state(elbow, 0.5, &vec![0.02; bodies.len()])?;
    let plain = Target::hold(DVector::from_element(1, elbow));
    let wanted = |target: &Target| -> Result<DVector<f64>, Box<dyn Error>> {
        Ok(lines
            .controller
            .track_ahead(&state, &lines.target(&plain), target, tracking)?
            .wanted_joint_forces)
    };
    let change = wanted(&lines.corrected_target(&plain, elbow, correction)?)?
        - wanted(&lines.target(&plain))?;
    println!("the correction's change of the wanted joint forces: {change:?}");
    for (index, value) in change.iter().enumerate() {
        let expected = if index == lines.elbow {
            -correction
        } else {
            0.0
        };
        assert!(
            (value - expected).abs() < 1e-6,
            "coordinate {index}: {value} N·m against {expected}"
        );
    }
    Ok(())
}

#[test]
fn the_line_muscles_beside_the_bodies_are_the_forearms_muscles_without_bodies() -> TestResult {
    // Tissue round 15. The muscles that pull on the bones beside the
    // bodies: every muscle of the forearm and hand without a body, none of
    // the bodies, none of the shoulder's. Since tissue round 24 extensor
    // carpi radialis brevis is a body by default, so not a line here; 21
    // lines (a model count).
    let tissue = common::variant::atlas_tissue()?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    let load = 2.0;
    let names = forearm_line_muscles(&definition.clone().grasping(load)?, &tissue);
    println!(
        "line muscles beside the bodies ({}): {}",
        names.len(),
        names.join(", ")
    );
    for body in &tissue.muscles {
        assert!(
            !names.contains(&body.name),
            "{} is a body and a line muscle",
            body.name
        );
    }
    for wanted in [
        "pronator_teres_ulnar",
        "pronator_quadratus",
        "supinator",
        "anconeus",
        "extensor_carpi_ulnaris",
        "flexor_carpi_radialis",
        "flexor_carpi_ulnaris",
        "palmaris_longus",
        "flexor_digitorum_superficialis",
        "flexor_digitorum_profundus",
        "flexor_pollicis_longus",
        "extensor_digitorum",
        "abductor_pollicis_longus",
    ] {
        assert!(
            names.iter().any(|name| name == wanted),
            "{wanted} is missing"
        );
    }
    assert_eq!(names.len(), 21);
    for shoulder in [
        "deltoid_acromial",
        "coracobrachialis",
        "latissimus_dorsi_middle",
    ] {
        assert!(
            !names.iter().any(|name| name == shoulder),
            "{shoulder} is a line muscle"
        );
    }

    // With the line muscles left out, the skeleton's line model is the one
    // grasp round 2 built (the toggle off is the path before).
    let bodies: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let mut joints = HELD_JOINTS.to_vec();
    joints.push(GRASP);
    let before = biomech_arm::tissue_arm::line_definition(
        &definition.clone().grasping(load)?,
        &tissue,
        &bodies,
    )?
    .holding(&joints);
    let now = held_line_definition(
        &definition,
        &tissue,
        &bodies,
        &HELD_JOINTS,
        load,
        Hold::Grasp,
    )?;
    assert_eq!(
        serde_json::to_string(&before)?,
        serde_json::to_string(&now)?
    );

    // The controller holds the grasp on the handle with the finger
    // muscles, as the line model's own curl does, and loads the finger
    // flexors beyond what the welded hand asks of them.
    let tracking = ElbowSettings::default().tracking;
    let flexors = |hold: Hold| -> Result<(f64, f64, LineMuscles), Box<dyn Error>> {
        let mut lines = LineMuscles::new(
            &definition,
            &tissue,
            &bodies,
            (load, hold),
            &Wrist::Held.controller_held(),
            0.2,
            0.02,
        )?;
        let elbow = 20.0_f64.to_radians();
        let resting = vec![0.02; bodies.len()];
        let still = lines.target(&Target::hold(DVector::from_element(1, elbow)));
        // The wanted activations at rest, then again from them.
        for _ in 0..2 {
            let state = lines.controller_state(elbow, 0.0, &resting)?;
            let wanted = lines
                .controller
                .track_ahead(&state, &still, &still, tracking)?
                .wanted_activations;
            lines.activations = lines
                .line_index
                .iter()
                .map(|&index| wanted[index])
                .collect();
        }
        let (moment, pulls) = lines.now(&DVector::from_element(1, elbow), &DVector::zeros(1))?;
        let finger_flexors: f64 = lines
            .names
            .iter()
            .zip(&pulls)
            .filter(|(name, _)| name.starts_with("flexor_digitorum"))
            .map(|(_, pull)| pull)
            .sum();
        Ok((finger_flexors, moment, lines))
    };
    let (grasped, grasped_moment, lines) = flexors(Hold::Grasp)?;
    let (welded, welded_moment, welded_lines) = flexors(Hold::Welded)?;
    println!(
        "holding 2 kg still at 20°: finger flexors {grasped:.1} N in the grasp, {welded:.1} N \
         welded; the line muscles' elbow moment {grasped_moment:+.3} and {welded_moment:+.3} N·m"
    );
    assert_eq!(lines.controller_arm.coordinates.len(), 2);
    assert_eq!(welded_lines.controller_arm.coordinates.len(), 1);
    assert!(grasped > welded + 10.0, "{grasped} N against {welded} N");

    // Their joint force on the elbow's skeleton is the sum of each one's
    // moment arm times its tension in the controller's model.
    let elbow = 60.0_f64.to_radians();
    let state = lines.controller_state(elbow, 0.5, &vec![0.02; bodies.len()])?;
    let controller_activations: Vec<f64> = {
        let mut all = vec![0.02; lines.controller.muscles().len()];
        for (&index, &a) in lines.line_index.iter().zip(&lines.activations) {
            all[index] = a;
        }
        all
    };
    let evaluation = lines.controller.evaluate(&state, &controller_activations)?;
    let summed: f64 = lines
        .line_index
        .iter()
        .map(|&index| {
            let muscle = &evaluation.muscles[index];
            muscle.moment_arms[lines.elbow] * muscle.state.tendon_force
        })
        .sum();
    let on_skeleton = lines.joint_forces(
        &DVector::from_element(1, elbow),
        &DVector::from_element(1, 0.5),
        &lines.activations,
    )?[0];
    assert!(
        (summed - on_skeleton).abs() < 1e-9,
        "{summed} N·m in the controller's model, {on_skeleton} N·m on the skeleton"
    );
    Ok(())
}

/// The line muscles beside the bodies on a skeleton with the elbow and the
/// forearm's rotation free (every other joint held, the grasp held closed
/// on the handle), for their moment about each (tissue round 15): the
/// forearm is held in the tissue elbow, so its moment there is what the
/// held joint carries.
fn line_muscles_on_elbow_and_forearm(elbow: &TissueElbow) -> Result<Option<Arm>, Box<dyn Error>> {
    let Some(lines) = &elbow.line_muscles else {
        return Ok(None);
    };
    let tissue = common::variant::tissue()?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    let held: Vec<&str> = HELD_JOINTS
        .iter()
        .copied()
        .filter(|joint| *joint != "forearm_pronation")
        .collect();
    let kept: Vec<&str> = lines.names.iter().map(String::as_str).collect();
    let both = grasped_line_definition(
        &definition,
        &tissue,
        &[],
        &kept,
        &held,
        elbow.settings.load,
        elbow.settings.hold,
    )?;
    let both = match elbow.settings.hold {
        Hold::Welded => both,
        Hold::Grasp => both.holding(&[GRASP]),
    };
    Ok(Some(Arm::assemble(both, Tendon::Rigid)?))
}

/// Prints each line muscle's elbow and forearm-rotation moment over the
/// curl (tissue round 15): its least and largest, and at the move's middle
/// and at the end, with its tension and activation there.
fn print_line_muscles(elbow: &TissueElbow, samples: &[ElbowSample], plan: &CurlPlan) -> TestResult {
    let Some(arm) = line_muscles_on_elbow_and_forearm(elbow)? else {
        println!("\nline muscles beside the bodies: omitted");
        return Ok(());
    };
    let names: Vec<String> = arm
        .model
        .muscles()
        .iter()
        .map(|muscle| muscle.name.clone())
        .collect();
    let (Some(elbow_index), Some(forearm)) = (
        arm.coordinate("elbow_flexion"),
        arm.coordinate("forearm_pronation"),
    ) else {
        return Err("the measuring arm lacks the elbow or the forearm".into());
    };
    let model = &arm.model;
    let reference = arm.reference_pose();
    // Per sample: each muscle's (elbow moment, forearm moment, tension).
    let mut per_sample = Vec::with_capacity(samples.len());
    let mut disagreement: f64 = 0.0;
    for sample in samples {
        let mut q = reference.clone();
        q[elbow_index] = sample.q;
        let mut qd = DVector::zeros(q.len());
        qd[elbow_index] = sample.qd;
        // Tissue round 23: the forearm's rotation where the skeleton turned
        // it, when it turns.
        if let Some(turned) = &sample.forearm {
            q[forearm] = turned.q;
            qd[forearm] = turned.qd;
        }
        let state = model.pack(&q, &qd, &sample.line_muscle_activations, &[])?;
        let evaluation = model.evaluate(&state, &sample.line_muscle_activations)?;
        let moments: Vec<(f64, f64, f64)> = evaluation
            .muscles
            .iter()
            .map(|muscle| {
                let force = muscle.state.tendon_force;
                (
                    muscle.moment_arms[elbow_index] * force,
                    muscle.moment_arms[forearm] * force,
                    force,
                )
            })
            .collect();
        // The two skeletons should agree on the elbow moment (printed, not
        // asserted, so that a long run is not lost to it).
        let total: f64 = moments.iter().map(|m| m.0).sum();
        disagreement = disagreement.max((total - sample.line_muscle_moment).abs());
        per_sample.push(moments);
    }
    println!(
        "\nline muscles: largest difference of their elbow moment between the elbow's skeleton \
         and the one with the forearm free {disagreement:.2e} N·m"
    );
    let range = |values: &mut dyn Iterator<Item = f64>| {
        values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| {
            (low.min(v), high.max(v))
        })
    };
    let moving = |sample: &&ElbowSample| sample.time >= plan.lead_in;
    let (low, high) = range(&mut samples.iter().filter(moving).map(|s| s.line_muscle_moment));
    let forearm_total = per_sample
        .iter()
        .zip(samples)
        .filter(|(_, sample)| moving(sample))
        .map(|(moments, _)| moments.iter().map(|m| m.1).sum::<f64>());
    let (forearm_low, forearm_high) = range(&mut forearm_total.into_iter());
    println!(
        "\nline muscles beside the bodies ({}): their elbow moment from the move's start on \
         {low:+.3} to {high:+.3} N·m; about the forearm's rotation (carried by the held joint, \
         or with the forearm free part of its balance) {forearm_low:+.3} to {forearm_high:+.3} N·m",
        names.len()
    );
    let middle = plan.lead_in + 0.5 * plan.duration;
    let nearest = |time: f64| {
        samples
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1.time - time).abs().total_cmp(&(b.1.time - time).abs()))
            .map(|(index, _)| index)
            .unwrap_or(0)
    };
    let (mid, end) = (nearest(middle), samples.len() - 1);
    println!(
        "\n| line muscle | elbow moment, least to largest (N·m) | forearm-rotation moment, least \
         to largest (N·m) | halfway: activation, tension, elbow, forearm | at the end: \
         activation, tension, elbow, forearm |\n|---|---|---|---|---|"
    );
    for (index, name) in names.iter().enumerate() {
        let (elbow_low, elbow_high) = range(
            &mut per_sample
                .iter()
                .zip(samples)
                .filter(|(_, sample)| moving(sample))
                .map(|(moments, _)| moments[index].0),
        );
        let (forearm_low, forearm_high) = range(
            &mut per_sample
                .iter()
                .zip(samples)
                .filter(|(_, sample)| moving(sample))
                .map(|(moments, _)| moments[index].1),
        );
        let cell = |at: usize| {
            let (e, f, force) = per_sample[at][index];
            format!(
                "{:.3}, {force:.1} N, {e:+.4}, {f:+.4}",
                samples[at].line_muscle_activations[index]
            )
        };
        println!(
            "| {name} | {elbow_low:+.4} to {elbow_high:+.4} | {forearm_low:+.4} to \
             {forearm_high:+.4} | {} | {} |",
            cell(mid),
            cell(end)
        );
    }
    Ok(())
}

/// Tissue round 16: the wrist's balance over the curl. On a skeleton with
/// the elbow and the wrist free (the forearm's rotation and the grasp held),
/// the muscles' wrist moments (each body's line muscle at the body's
/// activation, in the controller's picture, and the line muscles beside the
/// bodies) against the moment that holds the hand and the load still there
/// (inverse dynamics at rest, gravity included). The difference is what a
/// held wrist carries: near zero when the controller balances the wrist.
fn print_wrist_balance(
    elbow: &TissueElbow,
    samples: &[ElbowSample],
    plan: &CurlPlan,
) -> TestResult {
    let Some(lines) = &elbow.line_muscles else {
        println!("\nwrist balance: no line muscles, not measured");
        return Ok(());
    };
    let tissue = common::variant::tissue()?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    let bodies: Vec<&str> = elbow
        .bodies
        .bodies
        .iter()
        .map(|b| b.name.as_str())
        .collect();
    let kept: Vec<&str> = lines.names.iter().map(String::as_str).collect();
    // Tissue round 23: with the forearm turning in the skeleton, the
    // measuring arm turns it too, to where the run turned it.
    let turned = samples.iter().any(|sample| sample.forearm.is_some());
    let held = biomech_arm::tissue_elbow::controller_held(
        Wrist::Balanced,
        if turned { Forearm::Free } else { Forearm::Held },
    );
    let both = grasped_line_definition(
        &definition,
        &tissue,
        &bodies,
        &kept,
        &held,
        elbow.settings.load,
        elbow.settings.hold,
    )?;
    let both = match elbow.settings.hold {
        Hold::Welded => both,
        Hold::Grasp => both.holding(&[GRASP]),
    };
    let arm = Arm::assemble(both, Tendon::Rigid)?;
    let coordinate = |name: &str| {
        arm.coordinate(name)
            .ok_or_else(|| format!("the measuring arm lacks {name}"))
    };
    let elbow_index = coordinate("elbow_flexion")?;
    let wrist = [
        coordinate(Wrist::COORDINATES[0])?,
        coordinate(Wrist::COORDINATES[1])?,
    ];
    let model = &arm.model;
    let reference = arm.reference_pose();
    // Where each of the measuring arm's muscles takes its activation from.
    let source: Vec<(bool, usize)> = model
        .muscles()
        .iter()
        .map(|muscle| {
            bodies
                .iter()
                .position(|name| *name == muscle.name)
                .map(|index| (true, index))
                .or_else(|| {
                    lines
                        .names
                        .iter()
                        .position(|name| *name == muscle.name)
                        .map(|index| (false, index))
                })
                .ok_or_else(|| format!("{} is neither a body nor a line muscle", muscle.name))
        })
        .collect::<Result<_, _>>()?;
    let moving = |sample: &&ElbowSample| sample.time >= plan.lead_in;
    let mut largest = [0.0_f64; 2];
    let mut rows = Vec::new();
    let middle = plan.lead_in + 0.5 * plan.duration;
    let marks = [
        plan.lead_in,
        middle,
        plan.lead_in + plan.duration,
        plan.length(),
    ];
    let forearm_index = arm.coordinate(Forearm::COORDINATE);
    for sample in samples.iter().filter(moving) {
        let mut q = reference.clone();
        q[elbow_index] = sample.q;
        if let (Some(index), Some(turned)) = (forearm_index, &sample.forearm) {
            q[index] = turned.q;
        }
        let zero = DVector::zeros(q.len());
        let activations: Vec<f64> = source
            .iter()
            .map(|&(body, index)| {
                if body {
                    sample.activations[index]
                } else {
                    sample.line_muscle_activations[index]
                }
            })
            .collect();
        let state = model.pack(&q, &zero, &activations, &[])?;
        let muscles = model.evaluate(&state, &activations)?.muscle_joint_forces;
        let needed = model.skeleton().inverse_dynamics(&q, &zero, &zero, &[])?;
        let carried = [
            needed[wrist[0]] - muscles[wrist[0]],
            needed[wrist[1]] - muscles[wrist[1]],
        ];
        for (most, value) in largest.iter_mut().zip(carried) {
            if value.abs() > most.abs() {
                *most = value;
            }
        }
        if marks
            .iter()
            .any(|mark| (sample.time - mark).abs() < 0.5 * elbow.settings.time_step)
        {
            rows.push(format!(
                "| {:.2} s | {:.1}° | {:+.3}, {:+.3} | {:+.3}, {:+.3} | {:+.3}, {:+.3} |",
                sample.time,
                sample.q.to_degrees(),
                muscles[wrist[0]],
                muscles[wrist[1]],
                needed[wrist[0]],
                needed[wrist[1]],
                carried[0],
                carried[1]
            ));
        }
    }
    println!(
        "\nwrist balance ({:?} in the controller): the moment a held wrist carries, largest from \
         the move's start: flexion {:+.3} N·m, deviation {:+.3} N·m",
        elbow.settings.wrist, largest[0], largest[1]
    );
    println!(
        "| time | elbow | muscles' wrist moment: flexion, deviation (N·m) | needed to hold the \
         hand still | carried by a held wrist |\n|---|---|---|---|---|"
    );
    for row in rows {
        println!("{row}");
    }
    Ok(())
}

/// The sample of `samples` nearest to `time`.
/// Soft-tissue round ST1: one pair's own interface (the filler's tether)
/// over the curl's recorded frames.
struct TetherRecord {
    /// Each point's area and its slip at the first frame.
    first: Vec<(f64, Vector3<f64>)>,
    /// The largest, over the frames, of: the area-weighted mean slip since
    /// the first frame, the largest point's slip since then, the net shear
    /// force, the sum of the shear forces' sizes, and the largest change of
    /// gap (mm, mm, N, N, mm); with the time of the largest mean slip.
    largest: [f64; 5],
    at: f64,
    /// The same five at the last frame.
    last: [f64; 5],
}

impl TetherRecord {
    fn first(tractions: &[biomech::tissue::interface::InterfaceTraction]) -> Self {
        Self {
            first: tractions.iter().map(|t| (t.area, t.slip)).collect(),
            largest: [0.0; 5],
            at: f64::NAN,
            last: [0.0; 5],
        }
    }

    fn add(&mut self, time: f64, tractions: &[biomech::tissue::interface::InterfaceTraction]) {
        let (mut area, mut mean, mut most) = (0.0, 0.0, 0.0_f64);
        let (mut net, mut total, mut gap) = (Vector3::zeros(), 0.0, 0.0_f64);
        for (traction, (share, slip)) in tractions.iter().zip(&self.first) {
            let moved = (traction.slip - slip).norm();
            area += share;
            mean += moved * share;
            most = most.max(moved);
            net += traction.shear * traction.area;
            total += traction.shear.norm() * traction.area;
            gap = gap.max(traction.gap.abs());
        }
        let now = [
            mean / area.max(f64::MIN_POSITIVE) * 1e3,
            most * 1e3,
            net.norm(),
            total,
            gap * 1e3,
        ];
        if now[0] > self.largest[0] {
            self.at = time;
        }
        for (largest, value) in self.largest.iter_mut().zip(now) {
            *largest = largest.max(value);
        }
        self.last = now;
    }
}

/// Soft-tissue round ST1: the filler's tethers over the curl, and the
/// shortening of each belly (the slip the anatomy asks of each pair).
fn print_tethers(
    elbow: &TissueElbow,
    tethers: &std::collections::BTreeMap<(usize, usize), TetherRecord>,
    bellies_before: &[Option<f64>],
) {
    if tethers.is_empty() {
        return;
    }
    let shortening: Vec<Option<f64>> = (0..elbow.bodies.bodies.len())
        .map(|index| {
            Some(bellies_before.get(index).copied().flatten()? - elbow.bodies.belly_length(index)?)
        })
        .collect();
    println!(
        "\n| tethered pair (first on second) | points | area | mean slip since the curl's start: \
         largest (at), last | largest point's slip | net shear force: largest, last | sum of \
         shear forces: largest | largest change of gap | bellies' shortening: first, second, \
         difference |\n|---|---|---|---|---|---|---|---|---|"
    );
    let names: Vec<&str> = elbow
        .bodies
        .bodies
        .iter()
        .map(|b| b.name.as_str())
        .collect();
    for ((a, b), record) in tethers {
        let area: f64 = record.first.iter().map(|(share, _)| share).sum();
        let (sa, sb) = (shortening[*a], shortening[*b]);
        println!(
            "| {} on {} | {} | {:.1} cm² | {:.1} mm ({:.2} s), {:.1} mm | {:.1} mm | {:.3} N, {:.3} \
             N | {:.3} N | {:.2} mm | {}, {}, {} |",
            names[*a],
            names[*b],
            record.first.len(),
            area * 1e4,
            record.largest[0],
            record.at,
            record.last[0],
            record.largest[1],
            record.largest[2],
            record.last[2],
            record.largest[3],
            record.largest[4],
            sa.map_or("—".into(), |s| format!("{:.1} mm", s * 1e3)),
            sb.map_or("—".into(), |s| format!("{:.1} mm", s * 1e3)),
            sa.zip(sb)
                .map_or("—".into(), |(x, y)| format!("{:.1} mm", (x - y) * 1e3)),
        );
    }
}

fn at(samples: &[ElbowSample], time: f64) -> Option<&ElbowSample> {
    samples
        .iter()
        .min_by(|a, b| (a.time - time).abs().total_cmp(&(b.time - time).abs()))
}

/// The measurement behind acceptance claim A8: the tissue elbow follows the
/// line model's curl. See the top of the file for how to run it.
#[test]
#[ignore = "a measurement that takes the better part of an hour"]
fn measure_the_tissue_elbow_curling_a_two_kilogram_weight() -> TestResult {
    let started = Instant::now();
    // The claim's weight is 2 kg; `TISSUE_LOAD` (kilograms) tries another.
    let load = number("TISSUE_LOAD", 2.0);
    let mut elbow = build(load)?;
    println!("weight in the hand: {load} kg");
    let nodes: usize = elbow.bodies.bodies.iter().map(|b| b.facts.nodes).sum();
    let cubes: usize = elbow.bodies.bodies.iter().map(|b| b.facts.cubes).sum();
    let vertices: usize = (0..elbow.bodies.bodies.len())
        .map(|index| elbow.bodies.tissue.surface_positions(index).len())
        .sum();
    println!(
        "{} bodies on {:.0} mm cubes: {nodes} nodes, {cubes} cubes, {vertices} surface vertices; \
         {} pairs kept apart, {} groups solved separately; built in {:.1} s",
        elbow.bodies.bodies.len(),
        elbow.bodies.settings.spacing * 1e3,
        elbow.bodies.pairs.len(),
        elbow.bodies.tissue.group_count(),
        started.elapsed().as_secs_f64()
    );
    for body in &elbow.bodies.bodies {
        println!(
            "  {}: {} nodes, {} cubes",
            body.name, body.facts.nodes, body.facts.cubes
        );
    }

    // The bodies' first balance from their shapes as built, which the
    // builder makes free of overlap (issue I46), then the elbow is turned
    // to where the curl starts.
    let settling = Instant::now();
    let (in_bone, in_muscle) = elbow.start()?;
    println!(
        "overlap in the atlas pose as built, outside the attachment zones: {:.2} mm with bone, \
         {:.2} mm between the paired muscles; first balance in {:.0} s",
        in_bone * 1e3,
        in_muscle * 1e3,
        settling.elapsed().as_secs_f64()
    );
    print_fascia(&elbow, "after the first balance")?;
    let plan = plan();
    let resting = elbow.activations.clone();
    let turning = Instant::now();
    elbow.bring(plan.from, &resting, 0.01)?;
    println!(
        "turned to {:.0}° in {} solves, {:.0} s",
        plan.from.to_degrees(),
        elbow.solves,
        turning.elapsed().as_secs_f64()
    );

    // The curl.
    elbow.account = Default::default();
    let (solves_before, iterations_before) = (elbow.solves, elbow.iterations);
    let skeleton_before = elbow.skeleton_energy()?;
    let stored_before = elbow.stored_energy()?;
    let kinetic_before = elbow.tissue_kinetic_energy();
    let updates_before = elbow.bodies.tissue.augmentation_energy();
    let frame_interval = number("TISSUE_FRAME", FRAME_INTERVAL);
    let biceps = elbow.bodies.body("biceps_long").ok_or("no biceps")?;
    let brachialis = elbow.bodies.body("brachialis").ok_or("no brachialis")?;
    let forward = Vector3::x();
    let mut frames = Vec::new();
    // The stress at each recorded frame, when `TISSUE_STRESS_OUT` asks.
    let stress_out = std::env::var("TISSUE_STRESS_OUT").ok();
    let recorder = match &stress_out {
        // With the lattice (stress file version 3, round P17).
        Some(_) => Some(StressRecorder::new(&elbow.bodies)?.with_lattice()),
        None => None,
    };
    let mut stresses = Vec::new();
    let mut stress_seconds = 0.0;
    let mut thickness = Vec::new();
    let mut next_frame = 0.0;
    // Deepest overlap of one muscle's contact points with another muscle,
    // whether or not the two are kept apart, and between which.
    let mut overlap = (0.0_f64, 0, 0, 0.0);
    // The same among the pairs kept apart.
    let mut paired_overlap = (0.0_f64, 0, 0, 0.0);
    // Deepest contact point in bone at any solve: depth, body, bone, time.
    let mut in_bone = (0.0_f64, 0, 0, 0.0);
    // The cubes' deformation in the frames nearest 20° and 110° (issue
    // I44): how far that frame lay from the angle, its elbow angle, and each
    // body's measures.
    let mut deformed: [(f64, f64, Vec<Option<CubeDeformation>>); 2] = [
        (f64::INFINITY, 0.0, Vec::new()),
        (f64::INFINITY, 0.0, Vec::new()),
    ];
    // Round P10: the permanent interfaces' largest slip, pressure, shear
    // and gap over the recorded frames, by pair, when `TISSUE_PATH` names
    // `interfaces=`.
    let mut interfaces: std::collections::BTreeMap<(usize, usize), [f64; 4]> =
        std::collections::BTreeMap::new();
    // Soft-tissue round ST1: the pairs' own laws (the filler) by pair, and
    // the bodies' belly lengths at the first and last frames.
    let mut tethers: std::collections::BTreeMap<(usize, usize), TetherRecord> =
        std::collections::BTreeMap::new();
    let bellies_before: Vec<Option<f64>> = (0..elbow.bodies.bodies.len())
        .map(|index| elbow.bodies.belly_length(index))
        .collect();
    let running = Instant::now();
    let work = biomech::tissue::counters::snapshot();
    // The round-P7 counts start with the curl, not with its setup.
    let _ = common::solver::solver_work(&work);
    let _ = common::solver::switching(&[], &[]);
    let _ = common::solver::near_balance("setup");
    let mut membranous: Option<common::soft::Membranous> = None;
    let samples = elbow.follow(&plan, |sample, elbow| {
        if let Some(load) = &elbow.load {
            for (body, entry) in load.bodies.iter().enumerate() {
                for reaction in &entry.obstacles {
                    if reaction.deepest > in_bone.0 {
                        in_bone = (reaction.deepest, body, reaction.obstacle, sample.time);
                    }
                }
            }
        }
        if sample.time + 1e-9 >= next_frame {
            next_frame += frame_interval;
            for (slot, degrees) in [20.0_f64, 110.0].iter().enumerate() {
                let off = (sample.q.to_degrees() - degrees).abs();
                if off < deformed[slot].0 {
                    deformed[slot] = (
                        off,
                        sample.q,
                        (0..elbow.bodies.bodies.len())
                            .map(|index| elbow.bodies.cube_deformation(index))
                            .collect(),
                    );
                }
            }
            frames.push(Frame {
                time: sample.time,
                // Tissue round 23: every coordinate of the skeleton the
                // tissue moves (the elbow, and the forearm's rotation when
                // it turns).
                q: sample.pose.clone(),
                target: sample.pose_target.clone(),
                joint_forces: sample.joint_forces.clone(),
                activations: sample.activations.clone(),
                pulls: sample.pulls.clone(),
                surfaces: (0..elbow.bodies.bodies.len())
                    .map(|index| elbow.bodies.tissue.surface_positions(index))
                    .collect(),
            });
            if let Some(recorder) = &recorder {
                // A failure is kept and reported after the run (the
                // callback's error type is the elbow's).
                let computing = Instant::now();
                stresses.push(recorder.frame(
                    &elbow.bodies,
                    elbow.model.skeleton(),
                    &elbow.skeleton_pose(),
                    &elbow.activations,
                ));
                stress_seconds += computing.elapsed().as_secs_f64();
            }
            for (a, b, tractions) in elbow.bodies.tissue.interface_tractions()? {
                let entry = interfaces.entry((a, b)).or_insert([0.0; 4]);
                for traction in &tractions {
                    entry[0] = entry[0].max(traction.slip.norm());
                    entry[1] = entry[1].max(traction.pressure.abs());
                    entry[2] = entry[2].max(traction.shear.norm());
                    entry[3] = entry[3].max(traction.gap.abs());
                }
            }
            // Soft-tissue round ST1: each pair's own laws (the filler's
            // tethers) over the curl.
            let mut by_pair: std::collections::BTreeMap<
                (usize, usize),
                Vec<biomech::tissue::interface::InterfaceTraction>,
            > = std::collections::BTreeMap::new();
            for (a, b, _, tractions) in elbow.bodies.tissue.pair_law_tractions()? {
                by_pair.entry((a, b)).or_default().extend(tractions);
            }
            for ((a, b), tractions) in by_pair {
                let record = tethers
                    .entry((a, b))
                    .or_insert_with(|| TetherRecord::first(&tractions));
                record.add(sample.time, &tractions);
            }
            // Soft-tissue round ST9: the skin sleeve's membranous layer, when
            // the skin is built (`TISSUE_SOFT=skin`), at every frame.
            if let Some(facts) = &elbow.bodies.soft.skin {
                if let Ok(h) = common::soft::membranous_health(&elbow.bodies.tissue, facts) {
                    let worst = membranous.get_or_insert_with(Default::default);
                    *worst = common::soft::Membranous {
                        drift: worst.drift.max(h.drift),
                        unpaired: worst.unpaired.max(h.unpaired),
                        one: worst.one.max(h.one),
                        other: worst.other.max(h.other),
                        one_beyond: worst.one_beyond.max(h.one_beyond),
                        other_beyond: worst.other_beyond.max(h.other_beyond),
                        slip: worst.slip.max(h.slip),
                    };
                }
                println!(
                    "  t {:.3}: q {:.2}°; {}",
                    sample.time,
                    sample.q.to_degrees(),
                    common::soft::membranous_line(&elbow.bodies.tissue, facts)
                );
            }
            thickness.push((
                sample.time,
                sample.q,
                sample.activations[biceps],
                elbow.bodies.thickness(biceps, &forward, (0.3, 0.7)),
                sample.activations[brachialis],
                elbow.bodies.thickness(brachialis, &forward, (0.3, 0.7)),
            ));
            let count = elbow.bodies.bodies.len();
            for a in 0..count {
                for b in (0..count).filter(|&b| b != a) {
                    if let Ok(Some(found)) = elbow.bodies.overlap(a, b) {
                        if found.deepest > overlap.0 {
                            overlap = (found.deepest, a, b, sample.time);
                        }
                        let paired = elbow.bodies.pairs.contains(&(a.min(b), a.max(b)));
                        if paired && found.deepest > paired_overlap.0 {
                            paired_overlap = (found.deepest, a, b, sample.time);
                        }
                    }
                }
            }
        }
        if number("TISSUE_VERBOSE", 0.0) > 0.5 {
            println!(
                "t {:.3}: q {:.2}° target {:.2}°, moment {:.3} (line {:.3}), {} solves {} its, \
                 tissue kinetic {:.3e} J; deepest in bone {:.3} mm, in a kept muscle {:.3} mm \
                 (pressed in {:.3} mm, a tie moved {:.3} mm)",
                sample.time,
                sample.q.to_degrees(),
                sample.target.to_degrees(),
                sample.moment,
                sample.line_moment,
                sample.solves,
                sample.iterations,
                elbow.tissue_kinetic_energy(),
                sample.deepest_in_bone * 1e3,
                sample.deepest_in_muscle * 1e3,
                sample.deepest_press_in_muscle * 1e3,
                sample.widest_tie_displacement * 1e3
            );
            // Tissue round 23: the forearm's rotation, when it turns.
            if let Some(turned) = &sample.forearm {
                println!(
                    "      forearm {:+.2}° from its reference, {:+.3} rad/s; moment about it: \
                     tissue {:+.3} (bodies' lines {:+.3}), line muscles {:+.3} N·m; estimate \
                     {:+.3} N·m",
                    (turned.q - turned.target).to_degrees(),
                    turned.qd,
                    turned.moment,
                    turned.line_moment,
                    turned.line_muscle_moment,
                    turned.model_error
                );
            }
            // `TISSUE_SWITCHING_EACH_FRAME` with `TISSUE_PATH=switching`:
            // each frame's contact switching (it is then not summed at the
            // end).
            if std::env::var("TISSUE_SWITCHING_EACH_FRAME").is_ok() {
                if let Some(line) = common::solver::switching(&[], &[]).first() {
                    println!("      {line}");
                }
                // And the viscous term's largest strain rates under the
                // Newmark rule (round P9's diagnosis; changes no result).
                let [rate, acceleration, offset] =
                    biomech::tissue::viscosity::take_rate_extremes();
                if rate > 0.0 {
                    println!(
                        "      strain rates: largest |Ė| {rate:.3e} 1/s, |Ë| {acceleration:.3e} \
                         1/s², rate offset |b/k| {offset:.3e}"
                    );
                }
            }
            // The ledger so far, when kept: what a run stopped early keeps.
            if let Some(ledger) = &elbow.bodies.tissue.ledger {
                let steps: Vec<_> = ledger
                    .iter()
                    .filter(|line| line.time_step.is_some())
                    .copied()
                    .collect();
                let total = biomech::tissue::coupled::EnergyStep::total(&steps);
                println!(
                    "      ledger of the steps so far (J): muscles {:+.4}, bones {:+.4}, contact updates \
                     {:+.4} (solves' record {:+.4}), kinetic {:.3e}, viscous {:.4}, numerical \
                     {:+.4}, residual {:+.1e}",
                    total.muscle_work,
                    total.bone_work_bound + total.bone_work_contact,
                    total.contact_update,
                    total.contact_update_in_solve,
                    total.kinetic,
                    total.viscous,
                    total.numerical,
                    total.residual
                );
            }
        }
        Ok(())
    })?;
    let seconds = running.elapsed().as_secs_f64();
    if let Some(worst) = membranous {
        println!(
            "the skin sleeve's membranous layer over the curl (every frame): largest slip {:.2} mm; held planes' \
             drift {:.3} mm, at most {} unpaired; crossed {:.3} mm (superficial through deep) and {:.3} mm (deep \
             through superficial); beyond each node's own faceting {:.3} and {:.3} mm",
            worst.slip * 1e3,
            worst.drift * 1e3,
            worst.unpaired,
            worst.one * 1e3,
            worst.other * 1e3,
            worst.one_beyond.max(0.0) * 1e3,
            worst.other_beyond.max(0.0) * 1e3
        );
    }
    for ((a, b), [slip, pressure, shear, gap]) in &interfaces {
        println!(
            "interface {} / {}: largest slip {:.2} mm, pressure {:.0} Pa, shear {:.0} Pa, gap {:.4} mm",
            elbow.bodies.bodies[*a].name,
            elbow.bodies.bodies[*b].name,
            slip * 1e3,
            pressure,
            shear,
            gap * 1e3
        );
    }
    print_tethers(&elbow, &tethers, &bellies_before);
    println!("curl's {}", common::solver::solver_work(&work).0);
    for line in common::solver::near_balance("curl") {
        println!("{line}");
    }
    let names: Vec<String> = elbow.bodies.bodies.iter().map(|b| b.name.clone()).collect();
    for line in common::solver::switching(&names, &elbow.bodies.obstacles) {
        println!("curl's {line}");
    }
    for line in common::solver::why(&names) {
        println!("{line}");
    }
    for line in common::solver::diagnosis() {
        println!("{line}");
    }
    let steps = samples.len() - 1;
    let solves = elbow.solves - solves_before;
    let iterations = elbow.iterations - iterations_before;
    println!(
        "\ncost of the curl: {steps} steps of {:.0} ms in {seconds:.0} s ({:.2} s a step); {solves} \
         tissue solves, {:.1} iterations a solve; peak memory {:.0} MB",
        elbow.settings.time_step * 1e3,
        seconds / steps as f64,
        iterations as f64 / solves.max(1) as f64,
        peak_memory_megabytes()
    );
    if elbow.settings.step_control.is_some() {
        // How long the growing steps were, in base steps, and when.
        let mut lengths = std::collections::BTreeMap::new();
        for pair in samples.windows(2) {
            let multiple = ((pair[1].time - pair[0].time) / elbow.settings.time_step).round();
            let phase = if pair[0].time < plan.lead_in {
                "lead-in"
            } else if pair[0].time < plan.lead_in + plan.duration {
                "move"
            } else {
                "hold"
            };
            *lengths.entry((phase, multiple as usize)).or_insert(0) += 1;
        }
        println!("steps by phase and length in base steps: {lengths:?}");
    }

    // Motion.
    let worst = samples
        .iter()
        .filter(|sample| sample.time >= plan.lead_in)
        .map(|sample| (sample.q - sample.target).abs())
        .fold(0.0, f64::max);
    let lead_in_worst = samples
        .iter()
        .filter(|sample| sample.time < plan.lead_in)
        .map(|sample| (sample.q - sample.target).abs())
        .fold(0.0, f64::max);
    let last = samples.last().ok_or("no samples")?;
    let deepest_bone = samples
        .iter()
        .map(|s| s.deepest_in_bone)
        .fold(0.0, f64::max);
    let deepest_muscle = samples
        .iter()
        .map(|s| s.deepest_in_muscle)
        .fold(0.0, f64::max);
    println!(
        "\nmotion: largest distance from the target {:.2}° during the lead-in, {:.2}° from the \
         start of the move on; at the end {:.2}° from {:.0}° and turning at {:.3} rad/s",
        lead_in_worst.to_degrees(),
        worst.to_degrees(),
        (last.q - plan.to).to_degrees(),
        plan.to.to_degrees(),
        last.qd
    );
    // Tissue round 23: the forearm's rotation, when the skeleton turns it.
    if last.forearm.is_some() {
        let turned: Vec<(f64, ForearmSample)> = samples
            .iter()
            .filter_map(|s| s.forearm.map(|f| (s.time, f)))
            .collect();
        let off = |f: &ForearmSample| (f.q - f.target).to_degrees();
        let largest = |filter: &dyn Fn(f64) -> bool| {
            turned
                .iter()
                .filter(|(time, _)| filter(*time))
                .map(|(time, f)| (off(f), *time))
                .fold(
                    (0.0_f64, 0.0),
                    |a, b| if b.0.abs() > a.0.abs() { b } else { a },
                )
        };
        let (lead, lead_at) = largest(&|time| time < plan.lead_in);
        let (moving, moving_at) = largest(&|time| time >= plan.lead_in);
        let (_, end) = turned.last().ok_or("no samples")?;
        let mismatch = turned
            .iter()
            .filter(|(time, _)| *time >= plan.lead_in)
            .map(|(_, f)| f.moment - f.line_moment)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            });
        println!(
            "\nforearm's rotation (free in the skeleton): largest distance from its reference \
             {lead:+.2}° during the lead-in (at {lead_at:.2} s), {moving:+.2}° from the start of \
             the move on (at {moving_at:.2} s); at the end {:+.2}° and turning at {:.3} rad/s; the \
             bodies' moment about it less their lines' from the move's start {:+.3} to {:+.3} N·m; \
             at the end tissue {:+.3}, the bodies' lines {:+.3}, the line muscles beside them \
             {:+.3} N·m, the controller's estimate {:+.3} N·m",
            off(end),
            end.qd,
            mismatch.0,
            mismatch.1,
            end.moment,
            end.line_moment,
            end.line_muscle_moment,
            end.model_error
        );
    }
    println!(
        "contact: deepest penetration of a contact point {:.2} mm into bone; {} pairs of \
         muscles kept apart, deepest {:.2} mm; deepest overlap of any two muscles' surfaces, \
         outside their attachment zones, {:.2} mm ({} in {} at {:.2} s)",
        deepest_bone * 1e3,
        elbow.bodies.pairs.len(),
        deepest_muscle * 1e3,
        overlap.0 * 1e3,
        elbow.bodies.bodies[overlap.1].name,
        elbow.bodies.bodies[overlap.2].name,
        overlap.3
    );
    println!(
        "         among the pairs kept apart, deepest overlap of the surfaces {:.2} mm ({} in {} \
         at {:.2} s)",
        paired_overlap.0 * 1e3,
        elbow.bodies.bodies[paired_overlap.1].name,
        elbow.bodies.bodies[paired_overlap.2].name,
        paired_overlap.3
    );
    println!(
        "         deepest in bone at a sample: {:.2} mm, {} in {} at {:.2} s; contact pressures \
         updated {:+.4} J of stored energy",
        in_bone.0 * 1e3,
        elbow.bodies.bodies[in_bone.1].name,
        elbow
            .bodies
            .obstacles
            .get(in_bone.2)
            .map_or("?", String::as_str),
        in_bone.3,
        elbow.bodies.tissue.augmentation_energy()
    );

    // Work.
    let skeleton_gain = elbow.skeleton_energy()? - skeleton_before;
    let stored_gain = elbow.stored_energy()? - stored_before;
    let account = elbow.account;
    println!(
        "\nwork: the tissue's joint force did {:.3} J on the skeleton, the line muscles beside \
         the bodies {:.3} J, and joint damping took {:.4} J; the skeleton gained {:.3} J \
         (unaccounted {:+.4} J)",
        account.on_skeleton,
        account.line_muscles,
        account.damping,
        skeleton_gain,
        skeleton_gain - (account.on_skeleton + account.line_muscles - account.damping)
    );
    println!(
        "      the active fibres delivered {:.3} J; the tissue's passive structures and \
         contacts gained {:.3} J; fibres − (work on skeleton + stored) = {:+.3} J",
        account.fibres,
        stored_gain,
        account.fibres - (account.on_skeleton + stored_gain)
    );
    let updates = elbow.bodies.tissue.augmentation_energy() - updates_before;
    println!(
        "      the updates of the contact pressures changed the stored energy in place by \
         {updates:+.4} J during the curl; with that taken off the stored energy, fibres − \
         (work on skeleton + stored) = {:+.3} J",
        account.fibres - (account.on_skeleton + stored_gain - updates)
    );
    // With the tissue's own inertia its kinetic energy is part of the
    // account (zero otherwise); with its weight, the stored energy above
    // includes its gravitational energy.
    let kinetic_gain = elbow.tissue_kinetic_energy() - kinetic_before;
    println!(
        "      the tissue's own motion gained {kinetic_gain:.4} J of kinetic energy; fibres − \
         (work on skeleton + stored + kinetic) = {:+.3} J",
        account.fibres - (account.on_skeleton + stored_gain + kinetic_gain)
    );
    // The tissue's energy ledger, when `TISSUE_PATH` names `ledger`
    // (`TISSUE_LEDGER_OUT` names a file for its lines).
    common::solver::write_ledger(&elbow.bodies.tissue)?;

    // The line model's own curl, for comparison.
    // On the line model of the elbow alone (tissue round 23: the tissue's
    // skeleton may turn the forearm too; the line model's own curl holds it).
    let elbow_line = line_model(load)?
        .model
        .with_damping(DVector::from_element(1, elbow.settings.joint_damping))?;
    let line = line_curl(&elbow_line, &plan, elbow.settings.tracking, 0.001, 5)?;
    let line_worst = line
        .iter()
        .map(|sample| (sample.q - sample.target).abs())
        .fold(0.0, f64::max);
    let line_last = line.last().ok_or("no samples")?;
    println!(
        "line model of the same muscles: largest distance from the target {:.3}°, fibre \
         work {:.3} J, damping loss {:.4} J",
        line_worst.to_degrees(),
        line_last.fibre_work,
        line_last.damping_loss
    );
    let line_at = |time: f64| {
        line.iter()
            .min_by(|a, b| (a.time - time).abs().total_cmp(&(b.time - time).abs()))
    };

    println!(
        "\n| time | target | tissue elbow | line model | moment wanted from the muscles | \
         controller's estimate of the model's error | tissue moment | line muscles in the \
         tissue elbow's state | line model's own moment |\n|---|---|---|---|---|---|---|---|---|"
    );
    for share in [
        0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.25, 1.5,
    ] {
        let time = plan.lead_in + share;
        let (Some(sample), Some(other)) = (at(&samples, time), line_at(time)) else {
            continue;
        };
        println!(
            "| {:.2} s | {:.1}° | {:.1}° | {:.1}° | {:+.2} N·m | {:+.2} N·m | {:+.2} N·m | {:+.2} \
             N·m | {:+.2} N·m |",
            sample.time,
            sample.target.to_degrees(),
            sample.q.to_degrees(),
            other.q.to_degrees(),
            sample.wanted_moment,
            sample.model_error,
            sample.moment,
            sample.line_moment,
            other.moment
        );
    }
    println!(
        "\n| muscle | activation halfway through the move: tissue elbow, line model | pull: body, \
         its line muscle in the same state, line model's own | at the end: activation tissue, \
         line | pull: body, line in the same state, line model's own |\n|---|---|---|---|---|"
    );
    let middle = plan.lead_in + 0.5 * plan.duration;
    let (Some(mid), Some(mid_line)) = (at(&samples, middle), line_at(middle)) else {
        return Err("no samples".into());
    };
    for (index, body) in elbow.bodies.bodies.iter().enumerate() {
        let muscle = body.line.index;
        println!(
            "| {} | {:.3}, {:.3} | {:.1} N, {:.1} N, {:.1} N | {:.3}, {:.3} | {:.1} N, {:.1} N, \
             {:.1} N |",
            body.name,
            mid.activations[index],
            mid_line.activations[muscle],
            mid.pulls[index],
            mid.line_pulls[index],
            mid_line.pulls[muscle],
            last.activations[index],
            line_last.activations[muscle],
            last.pulls[index],
            last.line_pulls[index],
            line_last.pulls[muscle],
        );
    }

    // Tissue round 22: the bodies' cubes beyond the passive curve's
    // measured range at the curl's end, flagged as the line muscles are
    // (`biomech_arm::passive_range`); the curve is not changed.
    if let Some(limit) = biomech_arm::passive_range::measured_to(&elbow.arm) {
        println!(
            "\n| body at the end ({:.1}°) | activation | pull | fibre force: active, passive, passive \
             on the extrapolated curve | muscle volume beyond l {limit} | longest l \
             |\n|---|---|---|---|---|---|",
            elbow.q.to_degrees()
        );
        for (index, body) in elbow.bodies.bodies.iter().enumerate() {
            let found = biomech_arm::passive_range::body_beyond_measured(
                &elbow.bodies,
                index,
                elbow.activations.get(index).copied().unwrap_or(0.0),
                limit,
            )?;
            println!(
                "| {} | {:.3} | {:.1} N | {:.1} N, {:.1} N, {:.1} N | {:.1} % ({:.2} cm³) | {:.3} |",
                body.name,
                elbow.activations.get(index).copied().unwrap_or(f64::NAN),
                last.pulls.get(index).copied().unwrap_or(f64::NAN),
                found.active_force,
                found.passive_force,
                found.passive_force_beyond,
                100.0 * found.volume_share(),
                found.volume_beyond * 1e6,
                found.longest,
            );
            if let Some(flag) = found.flag("the curl's end", limit) {
                println!("{flag}");
            }
        }
    }

    print_line_muscles(&elbow, &samples, &plan)?;
    print_wrist_balance(&elbow, &samples, &plan)?;

    println!(
        "\n| time | elbow | biceps long head: activation, thickness | brachialis: activation, \
         thickness |\n|---|---|---|---|"
    );
    for (
        time,
        q,
        biceps_activation,
        biceps_thickness,
        brachialis_activation,
        brachialis_thickness,
    ) in &thickness
    {
        if ((time / frame_interval).round() as usize).is_multiple_of(5) {
            println!(
                "| {time:.2} s | {:.1}° | {biceps_activation:.3}, {:.1} mm | \
                 {brachialis_activation:.3}, {:.1} mm |",
                q.to_degrees(),
                biceps_thickness.unwrap_or(f64::NAN) * 1e3,
                brachialis_thickness.unwrap_or(f64::NAN) * 1e3
            );
        }
    }

    println!(
        "\n| frame | muscle | cubes | inverted | nearly inverted (volume ratio under {}) | \
         smallest volume ratio | distortion: median, 99th percentile, largest | distorted (over \
         {}) | fibre angle to the muscle's line: reference, now (mean) | now: 10th, 50th, 90th \
         percentile | fibre angle to the tendon's direction: reference, now |\n\
         |---|---|---|---|---|---|---|---|---|---|---|",
        NEAR_INVERTED, DISTORTED
    );
    for (_, q, measures) in &deformed {
        for (body, measure) in elbow.bodies.bodies.iter().zip(measures) {
            let Some(m) = measure else { continue };
            println!(
                "| {:.1}° | {} | {} | {} | {} | {:.3} | {:.2}, {:.2}, {:.2} | {} | {:.1}°, {:.1}° | \
                 {:.1}°, {:.1}°, {:.1}° | {:.1}°, {:.1}° |",
                q.to_degrees(),
                body.name,
                m.cubes,
                m.inverted,
                m.near_inverted,
                m.smallest_volume_ratio,
                m.distortion[0],
                m.distortion[1],
                m.distortion[2],
                m.distorted,
                m.fibre_angle_reference.to_degrees(),
                m.fibre_angle_now.to_degrees(),
                m.fibre_angle_spread_now[0].to_degrees(),
                m.fibre_angle_spread_now[1].to_degrees(),
                m.fibre_angle_spread_now[2].to_degrees(),
                m.tendon_angle_reference.to_degrees(),
                m.tendon_angle_now.to_degrees(),
            );
        }
    }

    // The recording.
    let first_frame = frames.first().ok_or("no frames")?;
    let recorded_bodies = elbow
        .bodies
        .bodies
        .iter()
        .zip(&first_frame.surfaces)
        .map(|(body, surface)| RecordedBody {
            name: body.name.clone(),
            vertices: surface.len(),
        })
        .collect();
    let mut recording = Recording::new(
        RecordingHeader {
            arm: elbow.arm.definition.name.clone(),
            description: format!(
                "The tissue elbow raising {} kg from {:.0}° to {:.0}° in {} s after {} s at rest, \
                 then holding for {} s; activations from the line model's controller.",
                elbow.settings.load,
                plan.from.to_degrees(),
                plan.to.to_degrees(),
                plan.duration,
                plan.lead_in,
                plan.hold
            ),
            coordinates: elbow.coordinate_names(),
            bodies: recorded_bodies,
            lattice_spacing: elbow.bodies.settings.spacing,
            frame_interval,
            frames: 0,
            origin: [0.0; 3],
            step: 0.0,
            // The weight held at the grip, as `TissueElbow::new` adds it
            // welded (`ArmDefinition::carrying`); no other external force.
            // Held in the grasp (the default since grasp round 2), half of
            // it is at the palm's contact with the handle and half at the
            // fingers': their mean lies within 0.2 mm of `grip`, the
            // handle's centre.
            load: Some(RecordedLoad::held_at(
                &elbow.arm.definition,
                "grip",
                elbow.settings.load,
            )?),
            bone_error: None,
        },
        frames,
    )?;
    // Bone round 2: the bones' strain range and the hand-position error
    // budget beside every run, in its summary and in the recording's header.
    // The bone budget's forearm is the ulna and the radius as one beam, so
    // it reads the elbow alone (tissue round 23: the forearm's turn, a few
    // degrees, at its reference there; `Recording::keeping`).
    let line_arm = line_model(load)?;
    let texts = BoneTexts::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(".."))?;
    let budget = BoneRange::of_run(
        &line_arm,
        &texts.files(),
        &recording_states(&line_arm, &recording.keeping(&["elbow_flexion"]))?,
    )?;
    print!("\n{}", budget.report());
    recording.header.bone_error = Some(budget.record());
    let bytes = recording.to_bytes()?;
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("models")
        .join("arm")
        .join("recordings");
    let read = Recording::from_bytes(&bytes)?;
    assert_eq!(read.header, recording.header);
    println!(
        "\nrecording: {} frames of {vertices} vertices, {} bytes, position step {:.1} µm",
        recording.frames.len(),
        bytes.len(),
        recording.header.step * 1e6
    );
    // Only the claim's run is recorded: 2 kg on 8 mm cubes; or any run to
    // the file `TISSUE_RECORDING_OUT` names, leaving the recording as it is.
    if let Ok(path) = std::env::var("TISSUE_RECORDING_OUT") {
        std::fs::write(&path, &bytes)?;
        println!("written to {path}");
    } else if (load - 2.0).abs() < 1e-9 && (elbow.bodies.settings.spacing - 0.008).abs() < 1e-12 {
        std::fs::create_dir_all(&directory)?;
        std::fs::write(directory.join("elbow-curl.kenrun"), &bytes)?;
        println!("written to models/arm/recordings/elbow-curl.kenrun");
    }
    if let Some(path) = &stress_out {
        let stresses: Vec<Vec<BodyStress>> = stresses.into_iter().collect::<Result<_, _>>()?;
        // The stress file names the recording by the bytes written.
        let identity = RunIdentity::of_recording_file(&bytes)?;
        let lattices = StressRecorder::lattices(&elbow.bodies)?;
        write_stress(
            path,
            &recording,
            identity,
            stresses,
            lattices,
            stress_seconds,
        )?;
    }
    println!("whole run {:.0} s", started.elapsed().as_secs_f64());

    // What the claim asks for and what holds.
    let short = (plan.to - last.q).to_degrees();
    let peak = samples
        .iter()
        .map(|sample| sample.q)
        .fold(f64::NEG_INFINITY, f64::max)
        .to_degrees();
    if short.abs() > 2.0 {
        println!(
            "\nNOT MET: the elbow peaks at {peak:.1}° and ends {short:.1}° short of the {:.0}° it \
             was to reach and hold with {load} kg.",
            plan.to.to_degrees()
        );
    } else {
        println!(
            "\nMET: the elbow peaks at {peak:.1}° and ends within {:.1}° of {:.0}° with {load} kg.",
            short.abs(),
            plan.to.to_degrees()
        );
    }
    assert!(
        skeleton_gain > 2.0,
        "the weight was not raised: the skeleton gained {skeleton_gain} J"
    );
    assert!(
        (skeleton_gain - (account.on_skeleton + account.line_muscles - account.damping)).abs()
            < 0.01 * account.on_skeleton,
        "the skeleton's energy is not accounted for"
    );
    // Tissue round T30 (the owner's review): `deepest_muscle` mixes a
    // contact's penetration with a sliding interface's `|g − g₀|`, which
    // counts an opening as well as a press. The two are kept apart below
    // and each is checked, beside the mixed check, which is kept until the
    // owner decides on it.
    // - Pressed in (a contact's penetration, an interface's press beyond its
    //   rest gap): the same tolerance as contact.
    // - A tie's displacement from rest (sliding, bonded), both ways: the
    //   displacement its penalty takes at the design contact pressure
    //   (derived, no new number: `SolveSettings::contact_pressure`, 1 MPa,
    //   what a muscle can press on its neighbours with, over the pairs'
    //   penalty `pair_penalty`, 1.25e9 Pa/m on 8 mm cubes: 0.8 mm). Beyond
    //   it the tie carries more than that pressure.
    let deepest_press = samples
        .iter()
        .map(|s| s.deepest_press_in_muscle)
        .fold(0.0, f64::max);
    let widest_tie = samples
        .iter()
        .map(|s| s.widest_tie_displacement)
        .fold(0.0, f64::max);
    let tie_limit = SolveSettings::default().contact_pressure / elbow.bodies.tissue.settings.body_stiffness;
    println!(
        "contact: deepest in bone {:.3} mm, in a kept muscle {:.3} mm, of which pressed in {:.3} mm \
         (limit {:.3} mm) and a tie moved from rest {:.3} mm (limit {:.3} mm, derived)",
        deepest_bone * 1e3,
        deepest_muscle * 1e3,
        deepest_press * 1e3,
        PENETRATION_TOLERANCE * 1e3,
        widest_tie * 1e3,
        tie_limit * 1e3
    );
    assert!(
        deepest_bone < PENETRATION_TOLERANCE && deepest_muscle < PENETRATION_TOLERANCE,
        "a contact point went {deepest_bone} m into bone or {deepest_muscle} m into a muscle"
    );
    assert!(
        deepest_press < PENETRATION_TOLERANCE,
        "a body pressed {deepest_press} m into another"
    );
    assert!(
        widest_tie < tie_limit,
        "an interface's tie moved {widest_tie} m from its rest, beyond the {tie_limit} m its \
         penalty takes at the design contact pressure"
    );
    print_fascia(&elbow, "at the end")?;
    // Muscles that are not kept apart overlap; by how much is printed above
    // and is not asserted.
    Ok(())
}

/// The fascia's membranes (tissue round 18), when built: for each membrane
/// and each body it lies on, the pressure across the interface (mean over
/// the reference area, and the largest), the largest slip and the largest
/// gap beyond the rest gap.
fn print_fascia(elbow: &TissueElbow, when: &str) -> TestResult {
    let facts = &elbow.bodies.fascia;
    if facts.membranes.is_empty() {
        return Ok(());
    }
    println!("fascia {when}:");
    for membrane in &facts.membranes {
        println!(
            "  {} (body {}): {} nodes, {} triangles, {:.1} cm², {} bound to bone, built stretched \
             {:.4}–{:.4} round the limb",
            membrane.name,
            membrane.body,
            membrane.nodes,
            membrane.triangles,
            membrane.area * 1e4,
            membrane.bound,
            membrane.prestretch.0,
            membrane.prestretch.1
        );
    }
    const MMHG: f64 = 133.322;
    for (membrane, onto, points) in elbow.bodies.tissue.slide_tractions()? {
        let area: f64 = points.iter().map(|p| p.area).sum();
        let mean = points.iter().map(|p| p.pressure * p.area).sum::<f64>() / area.max(1e-30);
        let largest = points.iter().map(|p| p.pressure).fold(f64::MIN, f64::max);
        let slip = points.iter().map(|p| p.slip.norm()).fold(0.0, f64::max);
        let gap = points.iter().map(|p| p.gap.abs()).fold(0.0, f64::max);
        let name = elbow
            .bodies
            .bodies
            .get(onto)
            .map_or("?", |body| body.name.as_str());
        println!(
            "  membrane {membrane} on {name}: {} points, {:.1} cm²; pressure mean {:.2} mmHg, \
             largest {:.2} mmHg; largest slip {:.2} mm, largest gap {:.3} mm",
            points.len(),
            area * 1e4,
            mean / MMHG,
            largest / MMHG,
            slip * 1e3,
            gap * 1e3
        );
    }
    Ok(())
}

/// Writes the stress of the recorded frames to `path` and prints, for the
/// frame of the largest flexor activation and the last frame, each body's
/// fibre, tendon, pressure and contact stresses.
fn write_stress(
    path: &str,
    recording: &Recording,
    identity: RunIdentity,
    stresses: Vec<Vec<BodyStress>>,
    lattices: Vec<BrickLattice>,
    seconds: f64,
) -> TestResult {
    let bodies = recording
        .header
        .bodies
        .iter()
        .map(|body| StressBody {
            name: body.name.clone(),
            vertices: body.vertices,
        })
        .collect();
    let times = recording.frames.iter().map(|frame| frame.time).collect();
    let file = StressRecording::new(
        recording.header.description.clone(),
        bodies,
        times,
        stresses,
    )?
    .for_run(identity)
    .with_lattice(lattices)?;
    let bytes = file.to_bytes()?;
    std::fs::write(path, &bytes)?;
    println!(
        "\nstress: {} frames, {} bytes, written to {path}; computed in {seconds:.1} s",
        file.frames.len(),
        bytes.len()
    );
    let peak = file
        .header
        .summaries
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| {
            let most = |list: &Vec<biomech_arm::tissue_stress::BodySummary>| {
                list.iter().map(|s| s.activation).fold(0.0, f64::max)
            };
            most(a).total_cmp(&most(b))
        })
        .map_or(0, |(frame, _)| frame);
    for frame in [peak, file.frames.len().saturating_sub(1)] {
        println!(
            "\nat {:.2} s: | body | activation | σ₀ (kPa) | nominal active fibre stress mean / p95 / \
             max (kPa) | tendon nominal mean / p95 / max (kPa) | pressure p05 / p95 (kPa) | \
             contact bone p95 / max (kPa) | contact muscle p95 / max (kPa) | ZZ relative |",
            file.header.times[frame]
        );
        for (body, summary) in file.header.bodies.iter().zip(&file.header.summaries[frame]) {
            println!(
                "| {} | {:.3} | {:.0} | {:.1} / {:.1} / {:.1} | {:.0} / {:.0} / {:.0} | {:.1} / {:.1} \
                 | {:.1} / {:.1} | {:.1} / {:.1} | {:.3} |",
                body.name,
                summary.activation,
                summary.specific_tension * 1e-3,
                summary.muscle_nominal_active_mean * 1e-3,
                summary.muscle_nominal_active_p95 * 1e-3,
                summary.muscle_nominal_active_max * 1e-3,
                summary.tendon_nominal_mean * 1e-3,
                summary.tendon_nominal_p95 * 1e-3,
                summary.tendon_nominal_max * 1e-3,
                summary.pressure_p05 * 1e-3,
                summary.pressure_p95 * 1e-3,
                summary.contact_bone_p95 * 1e-3,
                summary.contact_bone_max * 1e-3,
                summary.contact_muscle_p95 * 1e-3,
                summary.contact_muscle_max * 1e-3,
                summary.zz_relative
            );
        }
    }
    Ok(())
}

/// Soft-tissue round ST1, target T-I2 of R25a section 4 (a model check):
/// the tissue's passive elbow moment with the filler's tethers off and on,
/// the bodies at the curl's resting activations, turned by hand from 20° to
/// 110° in 15° steps (`TissueElbow::bring`, as the curl's lead-in turns
/// them), with the tethers' slip and force and each sweep's cost. R25a's
/// mark: the filler moves the passive moment by under 1 %, R14f section
/// 3.3's bound (about 12 mN·m from a bonded filler). `TISSUE_SWEEP` gives
/// other angles (degrees, comma-separated).
#[test]
#[ignore = "a measurement that takes about half an hour"]
fn measure_the_filler_on_a_passive_sweep() -> TestResult {
    let angles: Vec<f64> = std::env::var("TISSUE_SWEEP")
        .ok()
        .map(|text| {
            text.split(',')
                .filter_map(|item| item.trim().parse::<f64>().ok())
                .collect()
        })
        .unwrap_or_else(|| vec![20.0, 35.0, 50.0, 65.0, 80.0, 95.0, 110.0]);
    // `TISSUE_SWEEP_STEP` (degrees): the largest turn of one solve between
    // the angles, 1° unless it says otherwise (the same for both sweeps).
    let step = number("TISSUE_SWEEP_STEP", 1.0).to_radians();
    // `TISSUE_FILLER=on|off` runs that sweep alone (a long measurement
    // split in two); unset, both.
    let sweeps: Vec<bool> = match std::env::var("TISSUE_FILLER").as_deref() {
        Ok("on") => vec![true],
        Ok("off") => vec![false],
        _ => vec![false, true],
    };
    let mut moments = Vec::new();
    for &filler in &sweeps {
        let started = Instant::now();
        let mut elbow = build_as(2.0, Some(filler))?;
        elbow.start()?;
        elbow.settings.turn_step = step;
        let resting = elbow.activations.clone();
        let (solves, iterations) = (elbow.solves, elbow.iterations);
        let mut row = Vec::new();
        for degrees in &angles {
            elbow.bring(degrees.to_radians(), &resting, 0.01)?;
            let load = elbow.load.as_ref().ok_or("no load")?;
            let (mut slip, mut area, mut net, mut points) = (0.0, 0.0, 0.0, 0);
            for (_, _, _, tractions) in elbow.bodies.tissue.pair_law_tractions()? {
                let mut force = Vector3::zeros();
                for traction in &tractions {
                    slip += traction.slip.norm() * traction.area;
                    area += traction.area;
                    force += traction.shear * traction.area;
                }
                net += force.norm();
                points += tractions.len();
            }
            row.push(load.joint_forces[0]);
            println!(
                "filler {}: {degrees:.0}°: tissue moment {:+.4} N·m; tethers {points} points, \
                 {:.1} cm², mean slip from the first balance {:.2} mm, sum of the pairs' net \
                 shear forces {:.3} N; deepest in bone {:.2} mm, between bodies {:.2} mm",
                if filler { "on" } else { "off" },
                load.joint_forces[0],
                area * 1e4,
                slip / area.max(f64::MIN_POSITIVE) * 1e3,
                net,
                load.deepest_in_obstacle * 1e3,
                load.deepest_in_body * 1e3
            );
        }
        println!(
            "filler {}: the sweep took {} solves, {} iterations, {:.0} s (with the build and first \
             balance)",
            if filler { "on" } else { "off" },
            elbow.solves - solves,
            elbow.iterations - iterations,
            started.elapsed().as_secs_f64()
        );
        moments.push(row);
    }
    if moments.len() < 2 {
        return Ok(());
    }
    println!(
        "\n| elbow | passive moment, filler off | on | change | change over off |\n|---|---|---|---|---|"
    );
    for (index, degrees) in angles.iter().enumerate() {
        let (off, on) = (moments[0][index], moments[1][index]);
        println!(
            "| {degrees:.0}° | {off:+.4} N·m | {on:+.4} N·m | {:+.1} mN·m | {:+.2} % |",
            (on - off) * 1e3,
            100.0 * (on - off) / off.abs().max(f64::MIN_POSITIVE)
        );
    }
    Ok(())
}

/// Soft-tissue round ST1, target T-B1 of R25a section 4 (R14e section 6):
/// the subtendinous olecranon bursa. Over a recorded curl (the committed
/// recording, or the file `TISSUE_RECORDING` names), each triceps body's
/// surface vertices within 10 mm of the olecranon tip that lie within 1 mm
/// of the ulna at the curl's first frame, outside the insertion: how far
/// each one's gap to the ulna moves from its first-frame value. The
/// bodies meet bone by frictionless unilateral contact, which is the
/// bursa's law (sliding on a tied normal without friction, S T0) while the
/// walls stay together; R14e's healthy bound on the gap is 0.2 mm
/// (derived). Reads the recording; solves nothing.
#[test]
#[ignore = "a measurement that takes about a minute"]
fn measure_the_triceps_tendon_on_the_olecranon_in_the_recorded_curl() -> TestResult {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("models")
        .join("arm")
        .join("recordings")
        .join(std::env::var("TISSUE_RECORDING").unwrap_or_else(|_| "elbow-curl.kenrun".into()));
    let recording = Recording::from_bytes(&std::fs::read(path)?)?;
    let elbow = build(2.0)?;
    let tissue = common::variant::tissue()?;
    let definition = &elbow.arm.definition;
    let landmark = |name: &str| {
        definition
            .landmarks
            .iter()
            .find(|mark| mark.name == name)
            .map(|mark| Vector3::from(mark.at))
            .ok_or(format!("no {name} landmark"))
    };
    let drawn_tip = landmark("olecranon")?;
    let ulna_bone = tissue
        .bones
        .iter()
        .find(|bone| bone.name == "ulna")
        .ok_or("no ulna")?;
    let ulna_mesh = ulna_bone.surface.mesh()?;
    // Tissue round 20: joint round 16 extended the olecranon's tip 3.56 mm
    // beyond the landmark (the drawn bone's tip). `TISSUE_TIP=built` takes
    // the tip as built, the ulna's vertex farthest toward the elbow along
    // the ulna's axis (olecranon to ulnar styloid), as the tissue builder
    // measures the footprints from it; unset, the landmark, as in ST1.
    let tip = match std::env::var("TISSUE_TIP").as_deref() {
        Ok("built") => {
            let axis = (landmark("ulnar_styloid")? - drawn_tip)
                .try_normalize(1e-12)
                .ok_or("the ulna's landmarks coincide")?;
            let built = ulna_mesh
                .vertices()
                .iter()
                .min_by(|a, b| a.dot(&axis).total_cmp(&b.dot(&axis)))
                .copied()
                .ok_or("no ulna vertices")?;
            println!(
                "the olecranon's tip as built: {:.2} mm from the landmark, {:.2} mm beyond it along \
                 the ulna's axis",
                (built - drawn_tip).norm() * 1e3,
                (drawn_tip - built).dot(&axis) * 1e3
            );
            built
        }
        Ok(other) => return Err(format!("TISSUE_TIP: `{other}` is not `built`").into()),
        Err(_) => drawn_tip,
    };
    let ulna_tree = biomech::geometry::bvh::Bvh::build(&ulna_mesh)?;
    let carrier = elbow.arm.body(&ulna_bone.body).ok_or("no ulna body")?;
    let (link, reference) = (carrier.link, carrier.reference_origin);
    let skeleton = elbow.model.skeleton();
    // The point `x` (world, in the frame's pose) in the ulna's atlas frame.
    let to_atlas = |q: f64, x: &Vector3<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
        let kinematics = skeleton.kinematics(&DVector::from_element(1, q))?;
        let rotation = kinematics.rotation(link)?;
        let origin = kinematics.origin(link)?;
        Ok(rotation.transpose() * (x - origin) + reference)
    };
    println!(
        "| body | frames | vertices within 10 mm of the tip (outside the insertion), first frame | \
         their smallest gap to the ulna: first frame, smallest (at), largest (at), last frame \
         |\n|---|---|---|---|"
    );
    let mut closed = 0.0_f64;
    for name in ["triceps_long", "triceps_lateral", "triceps_medial"] {
        let index = elbow.bodies.body(name).ok_or("no triceps body")?;
        let insertion: std::collections::BTreeSet<u32> = tissue
            .muscle(name)
            .ok_or("no triceps definition")?
            .insertion
            .vertices
            .iter()
            .copied()
            .collect();
        // Frame by frame, the vertices that then lie within 10 mm of the tip
        // (the patch R14e takes for the bursa, a judgement) and the
        // smallest gap among them.
        let mut gaps = Vec::new();
        for frame in &recording.frames {
            let q = frame.q.first().copied().ok_or("no angle")?;
            let (mut count, mut smallest) = (0, f64::INFINITY);
            for (vertex, x) in frame.surfaces[index].iter().enumerate() {
                if insertion.contains(&(vertex as u32)) {
                    continue;
                }
                let atlas = to_atlas(q, x)?;
                if (atlas - tip).norm() > 0.010 {
                    continue;
                }
                count += 1;
                smallest = smallest.min(ulna_tree.closest_point(&atlas).distance);
            }
            gaps.push((frame.time, count, smallest));
        }
        let (Some(first), Some(last)) = (gaps.first(), gaps.last()) else {
            return Err("no frames".into());
        };
        let low = gaps
            .iter()
            .min_by(|x, y| x.2.total_cmp(&y.2))
            .ok_or("no frames")?;
        let high = gaps
            .iter()
            .filter(|g| g.2.is_finite())
            .max_by(|x, y| x.2.total_cmp(&y.2))
            .unwrap_or(first);
        closed = closed.max(high.2.min(f64::MAX));
        println!(
            "| {name} | {} | {} | {:.2} mm, {:.2} mm ({:.2} s), {:.2} mm ({:.2} s), {:.2} mm |",
            gaps.len(),
            first.1,
            first.2 * 1e3,
            low.2 * 1e3,
            low.0,
            high.2 * 1e3,
            high.0,
            last.2 * 1e3
        );
    }
    println!(
        "the triceps's deep face over the olecranon tip (the subtendinous bursa's patch): the \
         most open of the three bodies' smallest gaps over the curl {:.2} mm; R14e's healthy \
         bound on the bursa's gap 0.2 mm (the gap is to the bone's surface, unsigned)",
        closed * 1e3
    );
    Ok(())
}

/// Where and when the bodies of the recorded curl
/// (`models/arm/recordings/elbow-curl.kenrun`) lie inside each other: for
/// each frame, the deepest sample of each body inside each other body
/// (outside the attachment zones, as the curl measures it), where along
/// the body that sample lies (its station, 0 at the origin and 1 at the
/// insertion), and how far apart the middles of the bellies of the two
/// heads of biceps are. Reads the recording; solves nothing.
#[test]
#[ignore = "a measurement that takes about a minute"]
fn measure_where_the_recorded_bodies_overlap() -> TestResult {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("models")
        .join("arm")
        .join("recordings")
        .join(std::env::var("TISSUE_RECORDING").unwrap_or_else(|_| "elbow-curl.kenrun".into()));
    let recording = Recording::from_bytes(&std::fs::read(path)?)?;
    let elbow = build(2.0)?;
    let bodies = &elbow.bodies;
    let count = bodies.bodies.len();
    let active = |index: usize| -> Vec<bool> {
        bodies
            .tissue
            .body(index)
            .and_then(|body| body.touch.as_ref())
            .map(|touch| touch.active.clone())
            .unwrap_or_default()
    };
    let actives: Vec<Vec<bool>> = (0..count).map(active).collect();
    // Samples of body `a` in one frame: its active vertices and the centres
    // of triangles whose three vertices are active, each with its station
    // as a fraction of the body's stations.
    let samples = |a: usize, surface: &[Vector3<f64>]| -> Vec<(Vector3<f64>, f64)> {
        let info = &bodies.bodies[a];
        let stations = info.stations.count().max(1) as f64;
        let place = |vertex: usize| (info.station_of_point[vertex] as f64 + 0.5) / stations;
        let mut list: Vec<(Vector3<f64>, f64)> = surface
            .iter()
            .enumerate()
            .filter(|(vertex, _)| actives[a].get(*vertex).copied() == Some(true))
            .map(|(vertex, point)| (*point, place(vertex)))
            .collect();
        for corners in &info.triangles {
            if corners
                .iter()
                .all(|&c| actives[a].get(c as usize).copied() == Some(true))
            {
                let centre = corners
                    .iter()
                    .map(|&c| surface[c as usize])
                    .sum::<Vector3<f64>>()
                    / 3.0;
                let mean = corners.iter().map(|&c| place(c as usize)).sum::<f64>() / 3.0;
                list.push((centre, mean));
            }
        }
        list
    };
    let names: Vec<&str> = bodies.bodies.iter().map(|b| b.name.as_str()).collect();
    let long = bodies.body("biceps_long").ok_or("no biceps_long")?;
    let short = bodies.body("biceps_short").ok_or("no biceps_short")?;
    // Centre of the surface vertices of body `a` between two station
    // fractions.
    let middle = |a: usize, surface: &[Vector3<f64>], (from, to): (f64, f64)| {
        let info = &bodies.bodies[a];
        let stations = info.stations.count().max(1) as f64;
        let chosen: Vec<&Vector3<f64>> = surface
            .iter()
            .enumerate()
            .filter(|(vertex, _)| {
                let place = (info.station_of_point[*vertex] as f64 + 0.5) / stations;
                place >= from && place <= to
            })
            .map(|(_, point)| point)
            .collect();
        chosen.iter().copied().sum::<Vector3<f64>>() / chosen.len().max(1) as f64
    };
    println!(
        "| time | elbow | deepest overlaps over 1 mm: A in B, depth, station of A, samples of A \
         inside B | biceps heads: distance between the middles of their bellies (40–60 % of each) \
         |\n|---|---|---|---|"
    );
    // The atlas pose as built, before anything is solved, then the frames.
    let atlas = Frame {
        time: f64::NAN,
        q: vec![elbow.q],
        target: Vec::new(),
        joint_forces: Vec::new(),
        activations: Vec::new(),
        pulls: Vec::new(),
        surfaces: (0..count)
            .map(|index| bodies.tissue.surface_positions(index))
            .collect(),
    };
    // Tissue round 18: the deepest overlap of every ordered pair over the
    // recorded frames (the pose as built left out), whether kept apart or not.
    let mut worst = vec![(0.0_f64, f64::NAN); count * count];
    for frame in std::iter::once(&atlas).chain(&recording.frames) {
        let mut found = Vec::new();
        for b in 0..count {
            let other = DeformedSurface::new(&frame.surfaces[b], &bodies.bodies[b].triangles)?;
            for a in (0..count).filter(|&a| a != b) {
                let (mut deepest, mut station, mut inside) = (0.0_f64, 0.0, 0);
                for (point, place) in samples(a, &frame.surfaces[a]) {
                    let depth = other.depth(&point);
                    if depth > 0.0 {
                        inside += 1;
                    }
                    if depth > deepest {
                        deepest = depth;
                        station = place;
                    }
                }
                if frame.time.is_finite() && deepest > worst[a * count + b].0 {
                    worst[a * count + b] = (deepest, frame.time);
                }
                if deepest > 1e-3 {
                    found.push((deepest, a, b, station, inside));
                }
            }
        }
        found.sort_by(|x, y| y.0.total_cmp(&x.0));
        let text: Vec<String> = found
            .iter()
            .map(|(depth, a, b, station, inside)| {
                format!(
                    "{} in {} {:.1} mm at {:.2} ({inside})",
                    names[*a],
                    names[*b],
                    depth * 1e3,
                    station
                )
            })
            .collect();
        // How the short head's points that lie deeper than 5 mm in the long
        // head got there: their stations, and how far they and the long
        // head's surface near them moved from the atlas pose.
        let other = DeformedSurface::new(&frame.surfaces[long], &bodies.bodies[long].triangles)?;
        let (mut deep, mut moved, mut stations) = (0, Vector3::zeros(), (1.0_f64, 0.0_f64));
        let mut moved_long = Vector3::zeros();
        let short_now = &frame.surfaces[short];
        for (vertex, point) in short_now.iter().enumerate() {
            if actives[short].get(vertex).copied() != Some(true) || other.depth(point) < 5e-3 {
                continue;
            }
            deep += 1;
            moved += point - atlas.surfaces[short][vertex];
            let info = &bodies.bodies[short];
            let place = (info.station_of_point[vertex] as f64 + 0.5) / info.stations.count() as f64;
            stations = (stations.0.min(place), stations.1.max(place));
            // The long head's nearest vertex in the atlas pose.
            let nearest = atlas.surfaces[long]
                .iter()
                .enumerate()
                .min_by(|x, y| {
                    (x.1 - atlas.surfaces[short][vertex])
                        .norm()
                        .total_cmp(&(y.1 - atlas.surfaces[short][vertex]).norm())
                })
                .map_or(0, |(index, _)| index);
            moved_long += frame.surfaces[long][nearest] - atlas.surfaces[long][nearest];
        }
        if deep > 0 {
            let n = deep as f64;
            println!(
                "  short head deeper than 5 mm in the long head: {deep} vertices, stations \
                 {:.2}–{:.2}, moved from the atlas pose by ({:.1}, {:.1}, {:.1}) mm; the long \
                 head's surface next to them in the atlas pose by ({:.1}, {:.1}, {:.1}) mm",
                stations.0,
                stations.1,
                moved.x / n * 1e3,
                moved.y / n * 1e3,
                moved.z / n * 1e3,
                moved_long.x / n * 1e3,
                moved_long.y / n * 1e3,
                moved_long.z / n * 1e3
            );
        }
        let apart = (middle(long, &frame.surfaces[long], (0.4, 0.6))
            - middle(short, &frame.surfaces[short], (0.4, 0.6)))
        .norm();
        println!(
            "| {:.2} s | {:.1}° | {} | {:.1} mm |",
            frame.time,
            frame.q.first().copied().unwrap_or(f64::NAN).to_degrees(),
            text.join("; "),
            apart * 1e3
        );
    }
    let kept = |a: usize, b: usize| bodies.pairs.contains(&(a.min(b), a.max(b)));
    println!(
        "\n| pair (either way) | kept apart | deepest overlap over the frames | at |\n|---|---|---|---|"
    );
    for a in 0..count {
        for b in a + 1..count {
            let (depth, time) = if worst[a * count + b].0 >= worst[b * count + a].0 {
                worst[a * count + b]
            } else {
                worst[b * count + a]
            };
            let which = if worst[a * count + b].0 >= worst[b * count + a].0 {
                format!("{} in {}", names[a], names[b])
            } else {
                format!("{} in {}", names[b], names[a])
            };
            println!(
                "| {which} | {} | {:.2} mm | {} |",
                if kept(a, b) { "yes" } else { "no" },
                depth * 1e3,
                if time.is_finite() {
                    format!("{time:.2} s")
                } else {
                    "—".into()
                }
            );
        }
    }
    Ok(())
}

/// The fold of each edge of a surface shared by two triangles: the angle
/// between the two triangles' normals, in radians, with the station of the
/// edge (the mean of its two vertices' stations as a fraction of the body's,
/// 0 at the origin).
fn edge_folds(
    surface: &[Vector3<f64>],
    triangles: &[[u32; 3]],
) -> std::collections::BTreeMap<(u32, u32), f64> {
    let mut sides: std::collections::BTreeMap<(u32, u32), Vec<Vector3<f64>>> =
        std::collections::BTreeMap::new();
    for corners in triangles {
        let [a, b, c] = corners.map(|corner| surface[corner as usize]);
        let Some(normal) = (b - a).cross(&(c - a)).try_normalize(1e-18) else {
            continue;
        };
        for (from, to) in [(0, 1), (1, 2), (2, 0)] {
            let (p, q) = (corners[from], corners[to]);
            sides.entry((p.min(q), p.max(q))).or_default().push(normal);
        }
    }
    sides
        .into_iter()
        .filter_map(|(edge, normals)| match normals.as_slice() {
            [first, second] => Some((edge, first.dot(second).clamp(-1.0, 1.0).acos())),
            _ => None,
        })
        .collect()
}

/// Issue I44's count of sharp folds on the recorded curl
/// (`models/arm/recordings/elbow-curl.kenrun`, or `TISSUE_RECORDING`): for
/// each body, the edges of its surface that fold by less than 30° in the
/// frame nearest 20° of elbow flexion and by more than 60° in the frame
/// nearest 110°, all of them and those in the fifth of the body's stations
/// nearest its origin; beside them, the edges folded by more than 60° in
/// the atlas pose (the surface as built, before anything is solved), at 20°
/// and at 110°. Reads the recording; solves nothing.
#[test]
#[ignore = "a measurement that takes about a minute"]
fn measure_folds_in_the_recorded_curl() -> TestResult {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("models")
        .join("arm")
        .join("recordings")
        .join(std::env::var("TISSUE_RECORDING").unwrap_or_else(|_| "elbow-curl.kenrun".into()));
    let recording = Recording::from_bytes(&std::fs::read(path)?)?;
    let elbow = build(2.0)?;
    let bodies = &elbow.bodies;
    let nearest = |degrees: f64| {
        recording.frames.iter().min_by(|a, b| {
            let off = |frame: &Frame| {
                (frame.q.first().copied().unwrap_or(f64::NAN).to_degrees() - degrees).abs()
            };
            off(a).total_cmp(&off(b))
        })
    };
    let (Some(bent_little), Some(bent_far)) = (nearest(20.0), nearest(110.0)) else {
        return Err("no frames".into());
    };
    println!(
        "frames at {:.1}° ({:.2} s) and {:.1}° ({:.2} s)\n",
        bent_little.q[0].to_degrees(),
        bent_little.time,
        bent_far.q[0].to_degrees(),
        bent_far.time
    );
    println!(
        "| muscle | edges | folded under 30° at 20° and over 60° at 110° | of them in the fifth \
         nearest the origin | over 60° in the atlas pose | at 20° | at 110° |\n\
         |---|---|---|---|---|---|---|"
    );
    let (mut total, mut near_total) = (0, 0);
    for (index, info) in bodies.bodies.iter().enumerate() {
        let atlas = bodies.tissue.surface_positions(index);
        let built = edge_folds(&atlas, &info.triangles);
        let little = edge_folds(&bent_little.surfaces[index], &info.triangles);
        let far = edge_folds(&bent_far.surfaces[index], &info.triangles);
        let stations = info.stations.count().max(1) as f64;
        let place = |vertex: u32| (info.station_of_point[vertex as usize] as f64 + 0.5) / stations;
        let sharp = 60.0_f64.to_radians();
        let flat = 30.0_f64.to_radians();
        let (mut new, mut near) = (0, 0);
        for (edge, &fold) in &far {
            if fold > sharp && little.get(edge).is_some_and(|&before| before < flat) {
                new += 1;
                if 0.5 * (place(edge.0) + place(edge.1)) < 0.2 {
                    near += 1;
                }
            }
        }
        let count = |folds: &std::collections::BTreeMap<(u32, u32), f64>| {
            folds.values().filter(|&&fold| fold > sharp).count()
        };
        total += new;
        near_total += near;
        println!(
            "| {} | {} | {new} | {near} | {} | {} | {} |",
            info.name,
            far.len(),
            count(&built),
            count(&little),
            count(&far)
        );
    }
    println!("| all | | {total} | {near_total} | | | |");
    Ok(())
}

/// One muscle's belly in one state.
struct Measure {
    thickness: f64,
    largest_area: f64,
    largest_at: f64,
    length: f64,
    /// Place along the belly (0 at its upper end) and stretch of each station.
    stretches: Vec<(f64, f64)>,
}

/// Thickness and cross-section of the long head of biceps and of
/// brachialis against elbow angle (relaxed) and against activation (elbow
/// at 90°), beside the measurements in living people. See the top of the
/// file for how to run it.
#[test]
#[ignore = "a measurement that takes about a quarter of an hour"]
fn measure_thickness_against_elbow_angle_and_activation() -> TestResult {
    let mut elbow = build(2.0)?;
    elbow.start()?;
    let resting = elbow.activations.clone();
    let forward = Vector3::x();
    let names = ["biceps_long", "biceps_short", "brachialis"];
    let bodies: Vec<usize> = names
        .iter()
        .map(|name| elbow.bodies.body(name).ok_or("no such body"))
        .collect::<Result<_, _>>()?;
    let measure = |elbow: &TissueElbow, index: usize| -> Result<Measure, Box<dyn Error>> {
        let belly = elbow.bodies.belly(index).ok_or("no belly")?;
        let largest = belly
            .iter()
            .max_by(|a, b| a.area.total_cmp(&b.area))
            .ok_or("no stations")?;
        Ok(Measure {
            thickness: elbow
                .bodies
                .thickness(index, &forward, (0.3, 0.7))
                .ok_or("no thickness")?,
            largest_area: largest.area,
            largest_at: largest.place,
            length: elbow.bodies.belly_length(index).ok_or("no belly")?,
            stretches: belly.iter().map(|s| (s.place, s.stretch)).collect(),
        })
    };
    let settle_in_place = |elbow: &mut TissueElbow| -> Result<(), Box<dyn Error>> {
        let (angle, activations) = (elbow.q, elbow.activations.clone());
        for _ in 0..4 {
            elbow.place(angle, &activations, 0.05)?;
        }
        Ok(())
    };

    // Relaxed, against elbow angle.
    println!(
        "relaxed (activation {}), thickness along the forward direction over the middle 40 % of \
         the belly; largest cross-section and where it lies along the belly from its upper end; \
         length of the belly along its fibres\n",
        resting[0]
    );
    println!("| elbow | muscle | thickness | largest cross-section | at | belly length |");
    println!("|---|---|---|---|---|---|");
    let mut by_angle = Vec::new();
    for degrees in [7.0_f64, 25.0, 55.0, 80.0, 86.0, 90.0] {
        elbow.bring(degrees.to_radians(), &resting, 0.01)?;
        settle_in_place(&mut elbow)?;
        let mut row = Vec::new();
        for (name, &index) in names.iter().zip(&bodies) {
            let found = measure(&elbow, index)?;
            println!(
                "| {degrees:.0}° | {name} | {:.2} mm | {:.2} cm² | {:.0} % | {:.1} mm |",
                found.thickness * 1e3,
                found.largest_area * 1e4,
                found.largest_at * 100.0,
                found.length * 1e3
            );
            row.push(found);
        }
        by_angle.push((degrees, row));
    }
    // Shortening of the long head of biceps between 7° and 86° along its
    // belly, and its change of length between 25° and 80°.
    let find = |degrees: f64| {
        by_angle
            .iter()
            .find(|(angle, _)| (*angle - degrees).abs() < 1e-9)
            .map(|(_, row)| &row[0])
    };
    if let (Some(extended), Some(flexed)) = (find(7.0), find(86.0)) {
        println!(
            "\nlong head of biceps, shortening of its belly between 7° and 86° (relaxed), by \
             place along the belly from its lower end:"
        );
        for (from_lower, label) in [(0.2, "20 %"), (0.5, "50 %"), (0.8, "80 %")] {
            let place = 1.0 - from_lower;
            let nearest = |list: &[(f64, f64)]| {
                list.iter()
                    .min_by(|a, b| (a.0 - place).abs().total_cmp(&(b.0 - place).abs()))
                    .map(|found| found.1)
            };
            if let (Some(long), Some(short)) =
                (nearest(&extended.stretches), nearest(&flexed.stretches))
            {
                println!("  at {label}: {:.1} %", 100.0 * (1.0 - short / long));
            }
        }
        println!(
            "  whole belly: {:.1} % ({:.1} mm to {:.1} mm); thickness {:+.1} %, largest \
             cross-section {:+.1} %",
            100.0 * (1.0 - flexed.length / extended.length),
            extended.length * 1e3,
            flexed.length * 1e3,
            100.0 * (flexed.thickness / extended.thickness - 1.0),
            100.0 * (flexed.largest_area / extended.largest_area - 1.0)
        );
    }
    if let (Some(extended), Some(flexed)) = (find(25.0), find(80.0)) {
        println!(
            "long head of biceps, belly length at 25° less at 80° (relaxed): {:.1} mm",
            (extended.length - flexed.length) * 1e3
        );
    }

    // Elbow at 90°, against the activation of the elbow flexors.
    let flexors: Vec<usize> = [
        "biceps_long",
        "biceps_short",
        "brachialis",
        "brachioradialis",
    ]
    .iter()
    .map(|name| elbow.bodies.body(name).ok_or("no such body"))
    .collect::<Result<_, _>>()?;
    println!(
        "\nelbow held at 90°, the four elbow flexors at one activation and the other muscles \
         relaxed\n"
    );
    println!("| activation | muscle | thickness | change | largest cross-section | change |");
    println!("|---|---|---|---|---|---|");
    let mut relaxed: Vec<Option<(f64, f64)>> = vec![None; names.len()];
    let mut by_activation = Vec::new();
    for activation in [resting[0], 0.1, 0.2, 0.3, 0.5, 0.75, 1.0] {
        let mut wanted = resting.clone();
        for &index in &flexors {
            wanted[index] = activation;
        }
        elbow.bring(90.0_f64.to_radians(), &wanted, 0.01)?;
        settle_in_place(&mut elbow)?;
        let mut row = Vec::new();
        for (slot, (name, &index)) in names.iter().zip(&bodies).enumerate() {
            let found = measure(&elbow, index)?;
            let (thin, small) = *relaxed[slot].get_or_insert((found.thickness, found.largest_area));
            println!(
                "| {activation:.2} | {name} | {:.2} mm | {:+.2} mm ({:+.1} %) | {:.2} cm² | {:+.2} \
                 cm² ({:+.1} %) |",
                found.thickness * 1e3,
                (found.thickness - thin) * 1e3,
                100.0 * (found.thickness / thin - 1.0),
                found.largest_area * 1e4,
                (found.largest_area - small) * 1e4,
                100.0 * (found.largest_area / small - 1.0)
            );
            row.push((found.thickness, found.largest_area));
        }
        by_activation.push((activation, row));
    }

    // The measurements these are set beside.
    let rudroff = common::measurements("f_rudroff2008_elbow_flexor_thickness_fatigue.csv")?;
    let brachialis = common::row(&rudroff, "muscle", "brachialis")?;
    let hallock = common::measurements("f_hallock2018_biceps_csa_deformation.csv")?;
    let pappas = common::measurements("f_pappas2002_biceps_shortening.csv")?;
    let nelson = common::measurements("f_nelson2016_fascicle_length_vs_elbow.csv")?;
    println!("\nmeasured in living people:");
    println!(
        "  rudroff2008 (abstract), brachialis thickness over a contraction at 20 % of maximum \
         held to failure: {:.1} mm to {:.1} mm",
        common::number(brachialis, "thickness_initial_mean_m")? * 1e3,
        common::number(brachialis, "thickness_final_mean_m")? * 1e3
    );
    if let Some(row) = hallock.first() {
        println!(
            "  hallock2018, biceps brachii of one man at 30°, 60° and 90°: largest cross-section \
             at {:.0} % of the muscle's length from its upper end; under a load of {:.3} kg at \
             the wrist the cross-section grew by up to {:.1} cm² ({:.0} % of the unloaded), \
             thickness by the order of {:.0} mm",
            common::number(row, "max_csa_location_fraction_of_muscle_length_frac")? * 100.0,
            common::number(row, "load_high_kg")?,
            common::number(row, "max_delta_csa_under_load_m2")? * 1e4,
            common::number(row, "max_delta_csa_fraction_of_unloaded_csa_frac")? * 100.0,
            common::number(row, "thickness_change_under_load_order_of_magnitude_m")? * 1e3
        );
    }
    for row in &pappas {
        if row.get("measurement_line").map(String::as_str) == Some("centerline")
            && row.get("load_level_frac").map(String::as_str) == Some("0.05")
        {
            println!(
                "  pappas2002 (Table 2), biceps, shortening along the centreline between {:.0}° \
                 and {:.0}° at 5 % of maximum load, {:.0} % of the muscle's length from the \
                 lower tendon: {:.1} % (SD {:.1})",
                common::number(row, "elbow_angle_start_rad")?.to_degrees(),
                common::number(row, "elbow_angle_end_rad")?.to_degrees(),
                common::number(row, "position_from_distal_tendon_frac")? * 100.0,
                common::number(row, "shortening_mean_frac")? * 100.0,
                common::number(row, "shortening_sd_frac")? * 100.0
            );
        }
    }
    if let Some(row) = nelson.first() {
        println!(
            "  nelson2016, long head of biceps, relaxed: fascicles longer by {:.1} mm (SE {:.1}) \
             with the elbow at 25° than at 80°",
            common::number(row, "fascicle_length_change_with_elbow_extension_mean_m")? * 1e3,
            common::number(row, "fascicle_length_change_with_elbow_extension_se_m")? * 1e3
        );
    }
    println!(
        "  hodges2003 (abstract): thickness of biceps and brachialis changed markedly up to 30 % \
         of maximum contraction and little above"
    );

    // Directions the measurements show, which the model must share.
    let (first, last) = (
        &by_activation.first().ok_or("no rows")?.1,
        &by_activation.last().ok_or("no rows")?.1,
    );
    for slot in [0, 2] {
        assert!(
            last[slot].0 > first[slot].0,
            "{} does not thicken with activation",
            names[slot]
        );
    }
    if let (Some(extended), Some(flexed)) = (find(7.0), find(86.0)) {
        assert!(flexed.length < extended.length);
        assert!(flexed.largest_area > extended.largest_area);
    }
    Ok(())
}

/// Tissue round 25: one body's share of what the tissue does to the
/// skeleton, about the elbow and about the forearm's rotation, split by the
/// way it reaches the bones, with the body's pull and its line muscle's in
/// the same state at the same activation.
#[derive(Clone, Copy, Debug, Default)]
struct BodyShare {
    /// The body's joint forces through its attachments, its contact with
    /// the bones and the tendons that run on from it as lines; each
    /// `[elbow, forearm]`, N·m.
    attached: [f64; 2],
    contact: [f64; 2],
    tendon: [f64; 2],
    /// Pull on its insertion, N (as the curl's samples read it).
    pull: f64,
    /// Its line muscle: tension (N) and moment arms `[elbow, forearm]` (m).
    line_tension: f64,
    line_arms: [f64; 2],
    /// Why the levers differ, for a body bound at both ends with no tendon
    /// running on: the levers `[elbow, forearm]` (m) of a unit force along
    /// the pull on its insertion's link, where that pull acts (`own`), and
    /// along a straight string from there to where the pull on its origin
    /// acts (`string`); and the angle between the two directions, degrees.
    own_arms: Option<[f64; 2]>,
    string_arms: Option<[f64; 2]>,
    bend: f64,
}

impl BodyShare {
    fn total(&self, axis: usize) -> f64 {
        self.attached[axis] + self.contact[axis] + self.tendon[axis]
    }

    fn line_moment(&self, axis: usize) -> f64 {
        self.line_tension * self.line_arms[axis]
    }
}

/// A pull (N, world) and a point on its line of action (m, world).
type PullAt = (Vector3<f64>, Vector3<f64>);

/// Every body's [`BodyShare`] now, and the tissue's joint forces, with the
/// elbow's coordinate `e` and the forearm's `f` in the skeleton. Checks that
/// the bodies' shares sum to the tissue's joint forces.
fn body_shares(
    elbow: &TissueElbow,
    (e, f): (usize, usize),
) -> Result<(Vec<BodyShare>, [f64; 2]), Box<dyn Error>> {
    use nalgebra::Vector6;
    let load = elbow.load.as_ref().ok_or("no balance yet")?;
    let skeleton = elbow.model.skeleton();
    let q = elbow.skeleton_pose();
    let kinematics = skeleton.kinematics(&q)?;
    let links = skeleton.link_count();
    let bone_links: Vec<usize> = elbow
        .bodies
        .obstacles
        .iter()
        .map(|name| {
            elbow
                .arm
                .body(name)
                .map(|body| body.link)
                .ok_or_else(|| format!("no bone {name}"))
        })
        .collect::<Result<_, _>>()?;
    // A force and its moment about `link`'s origin (both in world
    // coordinates) as the spatial force on that link.
    let spatial = |link: usize,
                   force: &Vector3<f64>,
                   moment: &Vector3<f64>|
     -> Result<Vector6<f64>, Box<dyn Error>> {
        let to_link = kinematics.rotation(link)?.transpose();
        let (m, f) = (to_link * moment, to_link * force);
        Ok(Vector6::new(m.x, m.y, m.z, f.x, f.y, f.z))
    };
    let mut line_activations = vec![0.0; elbow.model.muscles().len()];
    for (body, a) in elbow.bodies.bodies.iter().zip(&elbow.activations) {
        line_activations[body.line.index] = *a;
    }
    let state = elbow
        .model
        .pack(&q, &elbow.skeleton_speeds(), &line_activations, &[])?;
    let evaluation = elbow.model.evaluate(&state, &line_activations)?;
    let mut shares = Vec::new();
    let mut sum = [0.0; 2];
    for (info, found) in elbow.bodies.bodies.iter().zip(&load.bodies) {
        let mut attached = vec![Vector6::zeros(); links];
        for entry in &found.attachments {
            attached[entry.link] += spatial(entry.link, &entry.force, &entry.moment)?;
        }
        let mut contact = vec![Vector6::zeros(); links];
        for reaction in &found.obstacles {
            let link = bone_links[reaction.obstacle];
            contact[link] += spatial(link, &reaction.force, &reaction.moment)?;
        }
        let total = skeleton.generalized_force(&q, &found.link_forces)?;
        let attached = skeleton.generalized_force(&q, &attached)?;
        let contact = skeleton.generalized_force(&q, &contact)?;
        // As the curl's samples read a body's pull.
        let pull = match info.insertion_link {
            Some(_) if !found.tendons.is_empty() => {
                found.tendons.first().map_or(0.0, |tendon| tendon.tension)
            }
            Some(link) => found
                .attachments
                .iter()
                .filter(|entry| entry.link == link)
                .map(|entry| entry.force.norm())
                .sum(),
            None => found.ties.iter().map(|tie| tie.force.norm()).sum(),
        };
        let report = &evaluation.muscles[info.line.index];
        let pair = |v: &DVector<f64>| [v[e], v[f]];
        // Where the pull on `link` acts: its line of action passes nearest
        // the link's origin `o` at `o + F × M / |F|²` (M about `o`).
        let acting = |link: usize| -> Result<Option<PullAt>, Box<dyn Error>> {
            let Some(entry) = found.attachments.iter().find(|entry| entry.link == link) else {
                return Ok(None);
            };
            let size = entry.force.norm_squared();
            if size < 1e-12 {
                return Ok(None);
            }
            let point = kinematics.origin(link)? + entry.force.cross(&entry.moment) / size;
            Ok(Some((entry.force, point)))
        };
        // The levers of a unit force along `direction` through `at` on `link`.
        let unit_arms = |link: usize, at: &Vector3<f64>, direction: &Vector3<f64>| {
            let mut forces = vec![Vector6::zeros(); links];
            let moment = (at - kinematics.origin(link)?).cross(direction);
            forces[link] = spatial(link, direction, &moment)?;
            Ok::<_, Box<dyn Error>>(pair(&skeleton.generalized_force(&q, &forces)?))
        };
        let (mut own_arms, mut string_arms, mut bend) = (None, None, f64::NAN);
        if let (Some(from), Some(to), true) = (
            info.origin_link,
            info.insertion_link,
            found.tendons.is_empty(),
        ) {
            if let (Some((pull_in, at_in)), Some((_, at_out))) = (acting(to)?, acting(from)?) {
                let own = pull_in.normalize();
                let string = (at_out - at_in).normalize();
                own_arms = Some(unit_arms(to, &at_in, &own)?);
                string_arms = Some(unit_arms(to, &at_in, &string)?);
                bend = own.dot(&string).clamp(-1.0, 1.0).acos().to_degrees();
            }
        }
        let (attached, contact, total) = (pair(&attached), pair(&contact), pair(&total));
        sum[0] += total[0];
        sum[1] += total[1];
        shares.push(BodyShare {
            attached,
            contact,
            tendon: [
                total[0] - attached[0] - contact[0],
                total[1] - attached[1] - contact[1],
            ],
            pull,
            line_tension: report.state.tendon_force,
            line_arms: [report.moment_arms[e], report.moment_arms[f]],
            own_arms,
            string_arms,
            bend,
        });
    }
    let tissue = [load.joint_forces[e], load.joint_forces[f]];
    for axis in 0..2 {
        assert!(
            (sum[axis] - tissue[axis]).abs() <= 1e-9 * (1.0 + tissue[axis].abs()),
            "the bodies' shares sum to {} N·m, the tissue's joint force is {} N·m",
            sum[axis],
            tissue[axis]
        );
    }
    Ok((shares, tissue))
}

/// Tissue round 25: turns the elbow to `angle` and the forearm's rotation
/// to `rotation` (radians) at the present activations, a degree (the
/// settings' turn) at a time.
fn turn_to(elbow: &mut TissueElbow, angle: f64, rotation: f64) -> TestResult {
    let (from_angle, from_rotation) = (elbow.q, elbow.forearm.ok_or("no forearm")?[0]);
    let parts = ((angle - from_angle)
        .abs()
        .max((rotation - from_rotation).abs())
        / elbow.settings.turn_step)
        .ceil()
        .max(1.0) as usize;
    let activations = elbow.activations.clone();
    let started = Instant::now();
    for part in 1..=parts {
        let share = part as f64 / parts as f64;
        elbow.forearm = Some([from_rotation + (rotation - from_rotation) * share, 0.0]);
        elbow.place(
            from_angle + (angle - from_angle) * share,
            &activations,
            0.01,
        )?;
    }
    println!(
        "  turned to {:.1}°, {:+.1}° in {parts} solves, {:.0} s ({} solves, {} iterations so far)",
        angle.to_degrees(),
        rotation.to_degrees(),
        started.elapsed().as_secs_f64(),
        elbow.solves,
        elbow.iterations
    );
    Ok(())
}

/// Tissue round 25: brings the bodies to `activations` where the elbow is
/// and solves twice more there, so that the shape is the balance of those
/// activations, not a step on the way. Returns how far the tissue's moment
/// about the forearm's rotation (coordinate `f`) moved over the last solve,
/// in N·m.
fn balance_at(
    elbow: &mut TissueElbow,
    activations: &[f64],
    f: usize,
) -> Result<f64, Box<dyn Error>> {
    elbow.bring(elbow.q, activations, 0.01)?;
    elbow.place(elbow.q, activations, 0.01)?;
    let before = elbow.load.as_ref().ok_or("no balance")?.joint_forces[f];
    elbow.place(elbow.q, activations, 0.01)?;
    Ok(elbow.load.as_ref().ok_or("no balance")?.joint_forces[f] - before)
}

/// Tissue round 25 (`docs/plans/accurate-arm-baseline/reports/tissue-round25.md`):
/// each body's moment about the forearm's rotation against its line
/// muscle's and against `ettema1998`'s measured forearm moment arms.
///
/// 1. **The recorded curl's end.** The committed recording's last frame
///    (elbow, forearm, activations) is balanced by hand, statically, and
///    each body's moment about the elbow and about the forearm's rotation is
///    printed beside its line's, split into what reaches the bones through
///    the attachments, through contact and through the tendons that run on
///    as lines. Then the controller's wanted activations there, with the
///    model-error corrections these give, without the forearm's, and with
///    each body's forearm error taken out in turn: which body's
///    disagreement moves the shares.
/// 2. **The levers, like for like with `ettema1998`** (Table 2: three
///    embalmed arms, sex and age not reported; strings; the forearm at 30°
///    of pronation, mid-prone and 30° of supination, the elbow over its
///    mid-range; pronation positive): at each elbow angle of `T25_ELBOWS`
///    (degrees; 85, the middle of elbow round E3's 60, 85 and 110) and each
///    forearm angle of `T25_PRONATIONS` (degrees of pronation; −78, the
///    curl's, and Ettema's −30, 0, 30), each body of `T25_BODIES` (the
///    flexors and the radial wrist extensors) alone is brought from rest to
///    `T25_ACTIVATION` (0.3); its lever about the rotation is the change of
///    its moment over the change of its pull, beside its line's moment arm,
///    Ettema's three arms and, for biceps and pronator teres,
///    `haugstvedt2001`'s figure. Each row also says why the lever differs
///    ([`print_why`]).
///
/// `T25_PARTS=curl,levers` chooses the parts. Prints; asserts only that
/// the bodies' shares sum to the tissue's joint forces. Tissue round 25 ran
/// it on the GPU: about two hours.
#[test]
#[ignore = "a measurement of about two hours"]
fn measure_the_forearm_moment_body_by_body() -> TestResult {
    let started = Instant::now();
    let mut elbow = build(2.0)?;
    let names = elbow.coordinate_names();
    let e = elbow.elbow_coordinate();
    let f = names
        .iter()
        .position(|name| name == Forearm::COORDINATE)
        .ok_or("the skeleton does not turn the forearm (TISSUE_PATH=forearm=free)")?;
    elbow.start()?;
    let reference = elbow.forearm.ok_or("no forearm")?[0];
    println!(
        "built and balanced in {:.0} s; the elbow at {:.2}°, the forearm's reference {:+.2}° of \
         pronation",
        started.elapsed().as_secs_f64(),
        elbow.q.to_degrees(),
        reference.to_degrees()
    );
    let rest = elbow.activations.clone();
    let parts = std::env::var("T25_PARTS").unwrap_or_else(|_| "curl,levers".into());
    if parts.contains("curl") {
        forearm_moment_at_the_curls_end(&mut elbow, (e, f))?;
        balance_at(&mut elbow, &rest, f)?;
    }
    if parts.contains("levers") {
        forearm_levers_against_ettema(&mut elbow, &rest, (e, f))?;
    }
    println!(
        "{} solves, {} iterations, {:.0} s",
        elbow.solves,
        elbow.iterations,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// Prints why each body's levers differ from its line's: the levers of its
/// insertion's own pull, of a straight string between where its two ends'
/// pulls act, and of its line, with the angle between the first two
/// ([`BodyShare::own_arms`]).
fn print_why(names: &[String], shares: &[BodyShare]) {
    println!(
        "\n| body | the insertion's own pull: elbow, forearm mm | a string between the ends' \
         pulls mm | the line's arms mm | angle between pull and string ° |"
    );
    println!("|---|---|---|---|---|");
    let show = |arms: Option<[f64; 2]>| {
        arms.map_or_else(
            || "–".to_string(),
            |[a, b]| format!("{:+.1}, {:+.1}", a * 1e3, b * 1e3),
        )
    };
    for (name, share) in names.iter().zip(shares) {
        println!(
            "| {name} | {} | {} | {:+.1}, {:+.1} | {:.1} |",
            show(share.own_arms),
            show(share.string_arms),
            share.line_arms[0] * 1e3,
            share.line_arms[1] * 1e3,
            share.bend
        );
    }
}

/// Part 1 of [`measure_the_forearm_moment_body_by_body`].
fn forearm_moment_at_the_curls_end(elbow: &mut TissueElbow, (e, f): (usize, usize)) -> TestResult {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/arm/recordings")
        .join(std::env::var("TISSUE_RECORDING").unwrap_or_else(|_| "elbow-curl.kenrun".into()));
    let recording = Recording::from_bytes(&std::fs::read(path)?)?;
    let at = |name: &str| {
        recording
            .header
            .coordinates
            .iter()
            .position(|c| c == name)
            .ok_or_else(|| format!("the recording has no {name}"))
    };
    let (re, rf) = (at("elbow_flexion")?, at(Forearm::COORDINATE)?);
    let last = recording.frames.last().ok_or("no frames")?;
    let body_names: Vec<String> = elbow.bodies.bodies.iter().map(|b| b.name.clone()).collect();
    let recorded: Vec<&str> = recording
        .header
        .bodies
        .iter()
        .map(|b| b.name.as_str())
        .collect();
    assert_eq!(
        recorded, body_names,
        "the recording's bodies are not the model's"
    );
    println!(
        "\n## The recorded curl's end, balanced by hand\n\nrecording at {:.3} s: elbow {:.2}°, \
         forearm {:+.2}°; the tissue's recorded moments: elbow {:+.4} N·m, forearm {:+.4} N·m",
        last.time,
        last.q[re].to_degrees(),
        last.q[rf].to_degrees(),
        last.joint_forces[re],
        last.joint_forces[rf]
    );
    turn_to(elbow, last.q[re], last.q[rf])?;
    let moved = balance_at(elbow, &last.activations, f)?;
    let (shares, tissue) = body_shares(elbow, (e, f))?;
    println!(
        "balanced: the tissue's moments elbow {:+.4} N·m, forearm {:+.4} N·m (the last solve \
         moved the forearm's by {moved:+.5} N·m)",
        tissue[0], tissue[1]
    );
    println!(
        "\n| body | a | pull N (recorded) | line N | elbow: body, line N·m | forearm: attached, \
         contact, tendon, **body**, line N·m | body − line about the forearm N·m |"
    );
    println!("|---|---|---|---|---|---|---|");
    let mut lines = [0.0; 2];
    for ((name, share), (a, recorded)) in body_names
        .iter()
        .zip(&shares)
        .zip(last.activations.iter().zip(&last.pulls))
    {
        lines[0] += share.line_moment(0);
        lines[1] += share.line_moment(1);
        println!(
            "| {name} | {a:.3} | {:.1} ({recorded:.1}) | {:.1} | {:+.3}, {:+.3} | {:+.4}, {:+.4}, \
             {:+.4}, **{:+.4}**, {:+.4} | {:+.4} |",
            share.pull,
            share.line_tension,
            share.total(0),
            share.line_moment(0),
            share.attached[1],
            share.contact[1],
            share.tendon[1],
            share.total(1),
            share.line_moment(1),
            share.total(1) - share.line_moment(1),
        );
    }
    println!(
        "| sum | | | | {:+.3}, {:+.3} | **{:+.4}**, {:+.4} | {:+.4} |",
        tissue[0],
        lines[0],
        tissue[1],
        lines[1],
        tissue[1] - lines[1]
    );
    print_why(&body_names, &shares);

    // The controller in this state: its wanted activations with the
    // corrections the static balance gives (the curl's estimates are these
    // differences, lagged), without the forearm's, and with each body's
    // forearm error taken out in turn.
    let line_muscles = elbow
        .line_muscles
        .as_ref()
        .ok_or("no line muscles beside the bodies")?;
    let (q, forearm) = (last.q[re], Some([last.q[rf], 0.0]));
    let state = line_muscles.controller_state_turned(q, 0.0, forearm, &last.activations)?;
    let hold = Target::hold(DVector::from_element(1, q));
    let index = |name: &str| {
        body_names
            .iter()
            .position(|n| n == name)
            .ok_or_else(|| format!("no {name}"))
    };
    let (bl, ba, br, pt) = (
        index("biceps_long")?,
        index("brachialis")?,
        index("brachioradialis")?,
        index("pronator_teres")?,
    );
    let wanted = |corrections: [f64; 2]| -> Result<Vec<f64>, Box<dyn Error>> {
        let ahead = line_muscles.corrected_target_turned(&hold, q, forearm, corrections)?;
        let command = line_muscles.controller.track_ahead(
            &state,
            &line_muscles.target(&hold),
            &ahead,
            elbow.settings.tracking,
        )?;
        Ok(line_muscles
            .body_index
            .iter()
            .map(|&i| command.wanted_activations[i])
            .collect())
    };
    let errors = [tissue[0] - lines[0], tissue[1] - lines[1]];
    println!(
        "\nthe model's errors here (the tissue less the bodies' lines): elbow {:+.3} N·m, \
         forearm {:+.4} N·m",
        errors[0], errors[1]
    );
    println!(
        "\n| the controller's corrections (elbow, forearm) N·m | BL | BA | BR | PT | BA/BL | BR/BL |"
    );
    println!("|---|---|---|---|---|---|---|");
    let mut cases = vec![
        ("none".to_string(), [0.0, 0.0]),
        ("the elbow's alone".to_string(), [errors[0], 0.0]),
        ("both".to_string(), errors),
    ];
    for (name, share) in body_names.iter().zip(&shares) {
        let own = share.total(1) - share.line_moment(1);
        if own.abs() > 0.005 {
            cases.push((
                format!("both, {name}'s forearm error taken out"),
                [errors[0], errors[1] - own],
            ));
        }
    }
    for (name, corrections) in cases {
        let a = wanted(corrections)?;
        println!(
            "| {name} ({:+.3}, {:+.4}) | {:.3} | {:.3} | {:.3} | {:.3} | {:.2} | {:.2} |",
            corrections[0],
            corrections[1],
            a[bl],
            a[ba],
            a[br],
            a[pt],
            a[ba] / a[bl],
            a[br] / a[bl]
        );
    }
    Ok(())
}

/// The degrees in the environment variable `name` (comma-separated), or
/// `otherwise`.
fn degrees_list(name: &str, otherwise: &[f64]) -> Result<Vec<f64>, Box<dyn Error>> {
    match std::env::var(name) {
        Ok(text) => Ok(text
            .split(',')
            .map(|item| item.trim().parse::<f64>())
            .collect::<Result<_, _>>()?),
        Err(_) => Ok(otherwise.to_vec()),
    }
}

/// `ettema1998`'s forearm moment arms (m, pronation positive) of the
/// segments `abbreviations` at `pronation` degrees of pronation (Ettema's
/// angle is supination: its −30° is 30° of pronation), every arm and
/// segment the table prints.
fn ettema_forearm_arms(abbreviations: &[&str], pronation: f64) -> Result<Vec<f64>, Box<dyn Error>> {
    let table = common::measurements("a_ettema1998_table2_elbow_forearm_moment_arms.csv")?;
    table
        .iter()
        .filter(|row| {
            row.get("motion").map(String::as_str) == Some("forearm pronation-supination")
                && row
                    .get("abbreviation")
                    .is_some_and(|a| abbreviations.contains(&a.as_str()))
                && row
                    .get("joint_angle_orig")
                    .and_then(|angle| angle.parse::<f64>().ok())
                    .is_some_and(|angle| (angle + pronation).abs() < 1e-9)
        })
        .map(|row| common::number(row, "moment_arm_m"))
        .collect()
}

/// `haugstvedt2001`'s forearm moment arm (m, pronation positive) of the
/// body `name` (its Fig. 3, read from the figure: eight arms, five men; the
/// elbow at 90°; the mean of the arms) at the plotted forearm angle nearest
/// to `pronation` degrees of pronation and within 15° of it, with that
/// angle; `None` where the figure has no such point or no such muscle.
fn haugstvedt_forearm_arm(
    name: &str,
    pronation: f64,
) -> Result<Option<(f64, f64)>, Box<dyn Error>> {
    let muscle = match name {
        "biceps_long" | "biceps_short" => "biceps brachii",
        "pronator_teres" => "pronator teres",
        _ => return Ok(None),
    };
    let table = common::measurements("a_haugstvedt2001_fig3_forearm_rotation_moment_arms.csv")?;
    let mut nearest: Option<(f64, f64)> = None;
    for row in &table {
        if row.get("muscle").map(String::as_str) != Some(muscle) {
            continue;
        }
        // The figure's angle is supination and its arms supinating
        // positive.
        let at = -common::number(row, "forearm_rotation_angle_orig")?;
        let arm = -common::number(row, "moment_arm_m")?;
        let off = (at - pronation).abs();
        if off <= 15.0 && nearest.is_none_or(|(best, _)| off < (best - pronation).abs()) {
            nearest = Some((at, arm));
        }
    }
    Ok(nearest)
}

/// The measured forearm moment arms of the body `name` (`ettema1998`'s
/// segments `abbreviations`) at `pronation` degrees of pronation, in
/// millimetres, as part 2 prints them.
fn measured_forearm_arms(
    name: &str,
    abbreviations: &[&str],
    pronation: f64,
) -> Result<String, Box<dyn Error>> {
    let mut parts = Vec::new();
    let ettema: Vec<String> = ettema_forearm_arms(abbreviations, pronation)?
        .iter()
        .map(|arm| format!("{:+.1}", arm * 1e3))
        .collect();
    if !ettema.is_empty() {
        parts.push(format!("Ettema {}", ettema.join(" ")));
    }
    if let Some((at, arm)) = haugstvedt_forearm_arm(name, pronation)? {
        parts.push(format!("Haugstvedt {:+.1} (at {at:+.0}°)", arm * 1e3));
    }
    Ok(if parts.is_empty() {
        "not measured".to_string()
    } else {
        parts.join("; ")
    })
}

/// Part 2 of [`measure_the_forearm_moment_body_by_body`].
fn forearm_levers_against_ettema(
    elbow: &mut TissueElbow,
    rest: &[f64],
    (e, f): (usize, usize),
) -> TestResult {
    // Ettema's forearm arms come from a fit without an elbow–forearm term
    // over the elbow's mid-range: 85°, the middle of elbow round E3's three
    // angles, unless `T25_ELBOWS` names others (each about an hour).
    let elbows = degrees_list("T25_ELBOWS", &[85.0])?;
    // Ettema's three angles and the curl's own (its reference, 78° of
    // supination), where only Haugstvedt's figure has measurements.
    let mut pronations = degrees_list("T25_PRONATIONS", &[-78.0, -30.0, 0.0, 30.0])?;
    pronations.sort_by(f64::total_cmp);
    let activation = number("T25_ACTIVATION", 0.3);
    // Only the balance at the end is read, so the activation is brought up
    // in steps of 0.1 (`T25_ACTIVATION_STEP`), not the curl's 0.025; two
    // more solves follow at the end (`balance_at`).
    elbow.settings.activation_step = number("T25_ACTIVATION_STEP", 0.15);
    // At rest the turns between the postures go 2° at a time
    // (`T25_TURN_STEP`, degrees), not the curl's 1°.
    elbow.settings.turn_step = number("T25_TURN_STEP", 2.0).to_radians();
    let chosen: Vec<String> = match std::env::var("T25_BODIES") {
        Ok(text) => text.split(',').map(|s| s.trim().to_string()).collect(),
        Err(_) => [
            "biceps_long",
            "biceps_short",
            "brachialis",
            "brachioradialis",
            "pronator_teres",
            "extensor_carpi_radialis_longus",
            "extensor_carpi_radialis_brevis",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect(),
    };
    let ettema = |name: &str| -> &'static [&'static str] {
        match name {
            "biceps_long" => &["BBl"],
            "biceps_short" => &["BBs"],
            "brachioradialis" => &["BR-p", "BR-d"],
            "pronator_teres" => &["PT"],
            "extensor_carpi_radialis_longus" => &["ECRL"],
            "extensor_carpi_radialis_brevis" => &["ECRB"],
            _ => &[],
        }
    };
    println!(
        "\n## The levers about the forearm's rotation, each body alone at activation \
         {activation}\n"
    );
    println!(
        "| elbow ° | pronation ° | body | Δpull N | Δ body's moment about the forearm N·m \
         (attached, contact, tendon) | body's lever mm | whole tissue's lever mm | line's arm \
         mm | body's elbow lever, line's mm | measured arms mm | the insertion's own pull, a \
         string between the ends' pulls (forearm) mm; their angle |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    // (body, pronation) → the levers found at each elbow angle: the body's,
    // the whole tissue's, the line's.
    let mut found: std::collections::BTreeMap<(String, i64), Vec<[f64; 3]>> =
        std::collections::BTreeMap::new();
    for (row, flexion) in elbows.iter().enumerate() {
        // Snake through the forearm's angles to keep the turns short.
        let order: Vec<f64> = if row % 2 == 0 {
            pronations.clone()
        } else {
            pronations.iter().rev().copied().collect()
        };
        for pronation in order {
            turn_to(elbow, flexion.to_radians(), pronation.to_radians())?;
            let moved = balance_at(elbow, rest, f)?;
            let (at_rest, tissue_at_rest) = body_shares(elbow, (e, f))?;
            println!(
                "| {flexion:.0} | {pronation:+.0} | (at rest: the tissue's moment about the \
                 forearm {:+.4} N·m, the last solve {moved:+.5}) | | | | | | | | |",
                tissue_at_rest[1]
            );
            let shape = elbow.bodies.tissue.shape();
            let load = elbow.load.clone();
            for name in &chosen {
                let Some(index) = elbow.bodies.body(name) else {
                    println!("| | | {name}: no such body | | | | | | | | |");
                    continue;
                };
                let mut activations = rest.to_vec();
                activations[index] = activation;
                balance_at(elbow, &activations, f)?;
                let (active, tissue) = body_shares(elbow, (e, f))?;
                let (now, then) = (&active[index], &at_rest[index]);
                let pull = now.pull - then.pull;
                let d = |a: [f64; 2], b: [f64; 2]| a[1] - b[1];
                let own = now.total(1) - then.total(1);
                let lever = own / pull;
                let whole = (tissue[1] - tissue_at_rest[1]) / pull;
                let line = now.line_arms[1];
                let measured = measured_forearm_arms(name, ettema(name), pronation)?;
                println!(
                    "| {flexion:.0} | {pronation:+.0} | {name} | {pull:.1} | {own:+.4} ({:+.4}, \
                     {:+.4}, {:+.4}) | {:+.2} | {:+.2} | {:+.2} | {:+.2}, {:+.2} | {} | {}, {}; \
                     {:.0}° |",
                    d(now.attached, then.attached),
                    d(now.contact, then.contact),
                    d(now.tendon, then.tendon),
                    lever * 1e3,
                    whole * 1e3,
                    line * 1e3,
                    (now.total(0) - then.total(0)) / pull * 1e3,
                    now.line_arms[0] * 1e3,
                    measured,
                    now.own_arms
                        .map_or_else(|| "–".to_string(), |arms| format!("{:+.1}", arms[1] * 1e3)),
                    now.string_arms
                        .map_or_else(|| "–".to_string(), |arms| format!("{:+.1}", arms[1] * 1e3)),
                    now.bend
                );
                found
                    .entry((name.clone(), pronation.round() as i64))
                    .or_default()
                    .push([lever, whole, line]);
                // Back to the balance at rest.
                elbow.bodies.tissue.set_shape(&shape)?;
                elbow.activations = rest.to_vec();
                elbow.load.clone_from(&load);
            }
        }
    }
    println!(
        "\n## Over the elbow's angles (Ettema's fit has no elbow–forearm cross-term)\n\n| body | \
         pronation ° | body's lever mm (range) | whole tissue's mm | line's arm mm | Ettema's \
         three arms mm (range), or Haugstvedt's |"
    );
    println!("|---|---|---|---|---|---|");
    for ((name, pronation), levers) in &found {
        let n = levers.len() as f64;
        let mean = |k: usize| levers.iter().map(|l| l[k]).sum::<f64>() / n * 1e3;
        let (low, high) = levers
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), l| {
                (lo.min(l[0]), hi.max(l[0]))
            });
        let measured = ettema_forearm_arms(ettema(name), *pronation as f64)?;
        let range = if measured.is_empty() {
            measured_forearm_arms(name, ettema(name), *pronation as f64)?
        } else {
            let (lo, hi) = measured
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                    (lo.min(*v), hi.max(*v))
                });
            format!(
                "{:+.1} to {:+.1} (n {})",
                lo * 1e3,
                hi * 1e3,
                measured.len()
            )
        };
        println!(
            "| {name} | {pronation:+} | {:+.2} ({:+.2} to {:+.2}) | {:+.2} | {:+.2} | {range} |",
            mean(0),
            low * 1e3,
            high * 1e3,
            mean(1),
            mean(2)
        );
    }
    Ok(())
}
