//! What the tissue solver costs on the arm's two long problems, and whether
//! a change to it leaves their answers as they were: the curl's setup and
//! first steps, and one balance of the ligament bodies at 90° under load
//! (rounds P1 and P2, `docs/plans/accurate-arm-baseline/reports/
//! p1-solver-performance.md`).
//!
//! The measurements are ignored tests. Run them optimised:
//!
//! ```text
//! cargo measure -p biomech_arm --test solver_cost -- --ignored --nocapture --test-threads 1
//! ```
//!
//! Each prints the time of each phase. With `SOLVER_DUMP` naming a
//! directory, each also writes the state after each phase there, every
//! number to all its digits (`SOLVER_LABEL`-phase.txt, the label `run`
//! unless given), so that two builds can be compared byte for byte with
//! `cmp`; `TISSUE_TRACE` prints a line after every search of the tissue, to
//! compare the searches' paths too. `SOLVER_STEPS` sets the curl's steps
//! (12), and `TISSUE_PATH` the path-changing ways, as in `tissue_lift.rs`.
//! `compare_two_recordings` compares two curl recordings
//! (`SOLVER_RECORDINGS=a.kenrun,b.kenrun`).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::fmt::Write as _;
use std::time::Instant;

use biomech::joint::statics::StaticSettings;
use biomech::model::Tendon;
use biomech::tissue::coupled::TissuePath;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::ligament_solids::LigamentSolidOptions;
use biomech_arm::real_elbow::{
    CartilageModel, ElbowDefinition, ElbowOptions, LigamentModel, Loads, RealElbow,
    ATLAS_ELBOW_JSON,
};
use biomech_arm::tissue_arm::{BodySettings, Contact, MuscleContact, SolveSettings};
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::{CurlPlan, ElbowError, ElbowSettings, TissueElbow};
use biomech_arm::tissue_recording::Recording;
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::DVector;

/// Writes `text` as phase `name` of this run, when `SOLVER_DUMP` is set.
fn dump(name: &str, text: &str) -> Result<(), Box<dyn Error>> {
    let Ok(directory) = std::env::var("SOLVER_DUMP") else {
        return Ok(());
    };
    let label = std::env::var("SOLVER_LABEL").unwrap_or_else(|_| "run".into());
    std::fs::create_dir_all(&directory)?;
    std::fs::write(format!("{directory}/{label}-{name}.txt"), text)?;
    Ok(())
}

/// The tissue elbow's state: every node, the stored energy, the joint and
/// contact forces, the deepest contacts, the pose and the activations.
fn elbow_state(elbow: &TissueElbow) -> Result<String, Box<dyn Error>> {
    let mut text = String::new();
    for index in 0..elbow.bodies.bodies.len() {
        for p in elbow.bodies.tissue.positions(index) {
            writeln!(text, "{index} {:e} {:e} {:e}", p.x, p.y, p.z)?;
        }
    }
    if let Some(load) = &elbow.load {
        writeln!(text, "energy {:e}", load.energy)?;
        for force in load.joint_forces.iter() {
            writeln!(text, "joint force {force:e}")?;
        }
        for force in load.contact_joint_forces.iter() {
            writeln!(text, "contact joint force {force:e}")?;
        }
        writeln!(
            text,
            "deepest {:e} {:e}",
            load.deepest_in_obstacle, load.deepest_in_body
        )?;
    }
    writeln!(
        text,
        "pressure updates {:e}",
        elbow.bodies.tissue.augmentation_energy()
    )?;
    writeln!(text, "q {:e} qd {:e}", elbow.q, elbow.qd)?;
    writeln!(text, "activations {:?}", elbow.activations)?;
    Ok(text)
}

/// The path-changing ways named in `TISSUE_PATH` (see `tissue_lift.rs`).
fn path() -> Result<TissuePath, Box<dyn Error>> {
    let mut path = TissuePath::default();
    let Ok(list) = std::env::var("TISSUE_PATH") else {
        return Ok(path);
    };
    for item in list.split(',').filter(|item| !item.is_empty()) {
        match item.split_once('=') {
            Some(("positive", steps)) => {
                path.newton.positive_steps_after_failure = steps.parse()?
            }
            Some(("pressures", fraction)) => path.pressure_change = Some(fraction.parse()?),
            None if item == "absolute" => path.newton.absolute_eigenvalues = true,
            None if item == "predictor" => path.newton.predictor = true,
            _ => return Err(format!("TISSUE_PATH: {item} is not a known way").into()),
        }
    }
    println!("path-changing ways: {path:?}");
    Ok(path)
}

#[test]
#[ignore = "a measurement of cost: about four minutes optimised on eight threads"]
fn measure_the_curl_setup_and_its_first_steps() -> TestResult {
    // The setup and first steps of `tissue_lift.rs`'s curl: the nine
    // bodies built, the atlas's overlaps removed in six stages, the elbow
    // turned to 20°, then the curl's first steps of 5 ms with 2 kg.
    let started = Instant::now();
    let tissue = TissueDefinition::atlas()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let mut elbow = TissueElbow::new(
        &definition,
        &tissue,
        &Contact {
            bones: true,
            muscles: MuscleContact::Near,
        },
        &BodySettings::with_spacing(0.008),
        &SolveSettings::default(),
        ElbowSettings {
            load: 2.0,
            ..ElbowSettings::default()
        },
    )?;
    if std::env::var("TISSUE_TRACE").is_ok() {
        elbow.bodies.tissue.trace = Some(|line| println!("TRACE {line}"));
    }
    elbow.bodies.tissue.path = path()?;
    println!("built in {:.1} s", started.elapsed().as_secs_f64());

    let phase = Instant::now();
    let (in_bone, in_muscle) = elbow.settle(6)?;
    println!(
        "settled in six stages in {:.1} s (overlap at the start {:.3} mm with bone, {:.3} mm \
         between muscles)",
        phase.elapsed().as_secs_f64(),
        in_bone * 1e3,
        in_muscle * 1e3,
    );
    dump("settled", &elbow_state(&elbow)?)?;

    let plan = CurlPlan::atlas_lift();
    let resting = elbow.activations.clone();
    let phase = Instant::now();
    elbow.bring(plan.from, &resting, 0.01)?;
    println!(
        "turned to {:.0}° in {:.1} s ({} solves)",
        plan.from.to_degrees(),
        phase.elapsed().as_secs_f64(),
        elbow.solves
    );
    dump("turned", &elbow_state(&elbow)?)?;

    let steps: usize = std::env::var("SOLVER_STEPS")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(12);
    let phase = Instant::now();
    let mut taken = 0;
    let mut failed = None;
    let outcome = elbow.follow(&plan, |sample, elbow| {
        if sample.time > 0.0 {
            taken += 1;
            println!(
                "step {taken}: {:.6}°, moment {:.6} N·m",
                sample.q.to_degrees(),
                sample.moment
            );
            if let Err(error) =
                elbow_state(elbow).and_then(|text| dump(&format!("step{taken}"), &text))
            {
                failed = Some(error.to_string());
            }
        }
        // Stop the curl after the steps wanted, by an error that is not one.
        if taken >= steps {
            return Err(ElbowError::NotAnElbow { found: usize::MAX });
        }
        Ok(())
    });
    match outcome {
        Err(ElbowError::NotAnElbow { found }) if found == usize::MAX => {}
        Err(error) => return Err(error.into()),
        Ok(_) => {}
    }
    if let Some(error) = failed {
        return Err(error.into());
    }
    let seconds = phase.elapsed().as_secs_f64();
    println!(
        "{taken} steps in {seconds:.1} s ({:.2} s a step); the whole run {:.1} s",
        seconds / taken.max(1) as f64,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// The ligament bodies' state in pose `q`: the pose, every node, the stored
/// energy and the last search.
fn ligament_state(elbow: &RealElbow, q: &DVector<f64>) -> Result<String, Box<dyn Error>> {
    let mut text = String::new();
    for value in q.iter() {
        writeln!(text, "q {value:e}")?;
    }
    if let Some(state) = elbow.solid_state(q)? {
        for (body, positions) in state.positions.iter().enumerate() {
            for p in positions {
                writeln!(text, "{body} {:e} {:e} {:e}", p.x, p.y, p.z)?;
            }
        }
        writeln!(text, "energy {:e}", state.energy)?;
        writeln!(
            text,
            "search {} {} {:e}",
            state.solve.iterations, state.solve.positive_steps, state.solve.residual
        )?;
    }
    Ok(text)
}

#[test]
#[ignore = "a measurement of cost: about seven minutes optimised on four threads"]
fn measure_one_ligament_balance_at_90_degrees_under_load() -> TestResult {
    // The elbow with ligament bodies and the cartilage foundation, without
    // gravity, the other joints held: its rest pose at 90° reached in steps
    // of 15°, then its balance under 2 N·m of valgus there (as in
    // `ligament_solids.rs`).
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let definition: ElbowDefinition = serde_json::from_str(ATLAS_ELBOW_JSON)?;
    arm.gravity = [0.0; 3];
    let options = ElbowOptions {
        ligaments: LigamentModel::atlas_solids(LigamentSolidOptions::default())?,
        cartilage: CartilageModel::Foundation,
        ..ElbowOptions::default()
    };
    let held = [
        "shoulder_flexion",
        "shoulder_abduction",
        "shoulder_rotation",
        "forearm_pronation",
        "wrist_flexion",
        "wrist_deviation",
    ];
    let elbow = RealElbow::assemble(arm.holding(&held), definition, Tendon::Rigid, &options)?;
    let c = elbow.coordinates;
    let statics = StaticSettings {
        tolerance: 1e-8,
        max_iterations: 200,
    };
    let phase = Instant::now();
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    let angle: f64 = 90.0;
    let steps = (angle / 15.0).ceil() as usize;
    for step in 1..=steps {
        q[c.flexion] = (angle * step as f64 / steps as f64).to_radians();
        q = elbow
            .settle_observed(&q, &c.free(), &Loads::default(), statics, &mut |_| {})?
            .q;
    }
    println!(
        "rest at 90° in {:.1} s: valgus {:.6}°",
        phase.elapsed().as_secs_f64(),
        q[c.valgus].to_degrees()
    );
    dump("rest90", &ligament_state(&elbow, &q)?)?;
    let phase = Instant::now();
    let loads = Loads {
        coordinate_forces: vec![(c.valgus, 2.0)],
        ..Loads::default()
    };
    let found = elbow.settle_observed(&q, &c.free(), &loads, statics, &mut |_| {})?;
    println!(
        "2 N·m of valgus at 90°: {:+.6}° in {:.1} s ({} iterations)",
        (found.q[c.valgus] - q[c.valgus]).to_degrees(),
        phase.elapsed().as_secs_f64(),
        found.iterations
    );
    dump("valgus90", &ligament_state(&elbow, &found.q)?)?;
    Ok(())
}

#[test]
#[ignore = "a comparison of two recordings named in SOLVER_RECORDINGS"]
fn compare_two_recordings() -> TestResult {
    // How far two curl recordings are apart, frame by frame: the elbow's
    // angle, its joint force, the activations, the pulls and the surfaces.
    let names = std::env::var("SOLVER_RECORDINGS")?;
    let (first, second) = names
        .split_once(',')
        .ok_or("SOLVER_RECORDINGS: two files, separated by a comma")?;
    let bytes = (std::fs::read(first)?, std::fs::read(second)?);
    let (a, b) = (
        Recording::from_bytes(&bytes.0)?,
        Recording::from_bytes(&bytes.1)?,
    );
    println!(
        "{} and {} frames; the same bytes: {}",
        a.frames.len(),
        b.frames.len(),
        bytes.0 == bytes.1
    );
    let largest = |x: &[f64], y: &[f64]| {
        x.iter()
            .zip(y)
            .map(|(u, v)| (u - v).abs())
            .fold(0.0, f64::max)
    };
    let (mut angle, mut force, mut activation, mut pull, mut surface) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (x, y) in a.frames.iter().zip(&b.frames) {
        angle = largest(&x.q, &y.q).max(angle);
        force = largest(&x.joint_forces, &y.joint_forces).max(force);
        activation = largest(&x.activations, &y.activations).max(activation);
        pull = largest(&x.pulls, &y.pulls).max(pull);
        for (p, r) in x.surfaces.iter().zip(&y.surfaces) {
            for (u, v) in p.iter().zip(r) {
                surface = (u - v).norm().max(surface);
            }
        }
    }
    println!(
        "largest differences over the frames: angle {:.4}°, joint force {:.4} N·m, activation \
         {activation:.4}, pull {pull:.3} N, surface position {:.3} mm",
        f64::to_degrees(angle),
        force,
        surface * 1e3
    );
    if let (Some(x), Some(y)) = (a.frames.last(), b.frames.last()) {
        println!(
            "last frame: {:.3}° and {:.3}°, joint force {:.4} and {:.4} N·m",
            x.q[0].to_degrees(),
            y.q[0].to_degrees(),
            x.joint_forces[0],
            y.joint_forces[0]
        );
    }
    Ok(())
}
