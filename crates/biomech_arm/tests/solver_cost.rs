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
//! (12), `SOLVER_SPACING` the lattice spacing in metres (0.008),
//! `SOLVER_STOP=first` stops after the first balance, and `TISSUE_PATH` the path-changing ways, as in `tissue_lift.rs`;
//! with `multigrid` or `multigrid-shadow` among them a summary of the
//! multigrid's solves is printed at the end.
//! `SOLVER_SAMPLE=move:DEGREES:SECONDS` measures large moves instead of the
//! turn and the steps (round SOLVE3); with it, `SOLVER_SAMPLE_RECORDING`
//! takes the activations from another recording, `SOLVER_SAMPLE_SCALES`
//! balances again with them scaled, and `SOLVER_SAMPLE_SETTLE=N:DT` holds
//! each balance still for N solves of DT seconds first (round T27). Round
//! T28 adds `SOLVER_SAMPLE_ACTIVATIONS` (activations given in place of the
//! curl's), `SOLVER_SAMPLE_PROBE=D` (each body's activation raised by D in
//! turn), the line model's moment beside the bodies' at every balance, the
//! account of work and the ledger at the end, and
//! `SOLVER_SAMPLE=replay:FROM:TO`, which drives the bodies along a stretch
//! of the recording's own pose and activations. `compare_two_recordings` compares two curl recordings
//! (`SOLVER_RECORDINGS=a.kenrun,b.kenrun`).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::fmt::Write as _;
use std::time::Instant;

use biomech::joint::statics::StaticSettings;
use biomech::model::Tendon;
use biomech::tissue::counters::{self, Counts};
use biomech::tissue::coupled::TissuePath;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::ligament_solids::LigamentSolidOptions;
use biomech_arm::real_elbow::{
    CartilageModel, ElbowDefinition, ElbowOptions, LigamentModel, Loads, RealElbow,
    ATLAS_ELBOW_JSON,
};
use biomech_arm::tissue_arm::{BodySettings, Contact, MuscleContact, SolveSettings};
use biomech_arm::tissue_elbow::{CurlPlan, ElbowError, ElbowSettings, TissueElbow};
use biomech_arm::tissue_mass::TissueMass;
use biomech_arm::tissue_recording::Recording;
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::DVector;

/// The committed curl, for the activations of round SOLVE3's move sample
/// (`SOLVER_SAMPLE`).
const RECORDED_CURL: &[u8] = include_bytes!("../../../models/arm/recordings/elbow-curl.kenrun");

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

/// Writes the tissue elbow's state as phase `name` (`SOLVER_DUMP`), and its
/// surface vertices beside it as phase `name-surface`, in the same form as
/// the nodes, so that [`compare_two_states`] compares either.
fn dump_elbow(name: &str, elbow: &TissueElbow) -> Result<(), Box<dyn Error>> {
    dump(name, &elbow_state(elbow)?)?;
    let mut text = String::new();
    for index in 0..elbow.bodies.bodies.len() {
        for p in elbow.bodies.tissue.surface_positions(index) {
            writeln!(text, "{index} {:e} {:e} {:e}", p.x, p.y, p.z)?;
        }
    }
    dump(&format!("{name}-surface"), &text)
}

/// The path-changing ways named in `TISSUE_PATH`
/// ([`common::solver::tissue_path`]).
fn path() -> Result<TissuePath, Box<dyn Error>> {
    common::solver::tissue_path()
}

/// Prints the solver's work since `earlier` and, when the searches
/// diagnose, the curvature probes; returns the counts now.
fn report_work(earlier: &Counts, phase: &str) -> Counts {
    let (line, now) = common::solver::solver_work(earlier);
    println!("{line}");
    for line in common::solver::near_balance(phase) {
        println!("{line}");
    }
    for line in common::solver::diagnosis() {
        println!("{line}");
    }
    // Round SOLVE2: the CPU's evaluations by part (`KENOMA_TERM_PROFILE`).
    for line in biomech::tissue::counters::term_profile() {
        println!("{line}");
    }
    // Round SOLVE3: the nonlinear elimination's work (`relax=F`).
    if let Some(line) = biomech::tissue::relax::summary() {
        println!("{line}");
    }
    now
}

/// The tissue's weight and inertia named in `TISSUE_PATH`
/// ([`common::solver::tissue_mass`]).
fn tissue_mass() -> Result<TissueMass, Box<dyn Error>> {
    common::solver::tissue_mass()
}

#[test]
#[ignore = "a measurement of cost: about four minutes optimised on eight threads"]
fn measure_the_curl_setup_and_its_first_steps() -> TestResult {
    // The setup and first steps of `tissue_lift.rs`'s curl: the nine
    // bodies built, their first balance from the shapes as built, the
    // elbow turned to 20°, then the curl's first steps of 5 ms with 2 kg.
    let started = Instant::now();
    // The lattice spacing, 8 mm unless `SOLVER_SPACING` (metres) says.
    let spacing: f64 = match std::env::var("SOLVER_SPACING") {
        Ok(text) => text.parse()?,
        Err(_) => 0.008,
    };
    // The committed model, or the variant `KENOMA_VARIANT` names (round
    // P17: `medial-114` is the model before the triceps change).
    let tissue = common::variant::tissue()?;
    let definition: ArmDefinition = common::variant::arm_definition()?;
    println!("model: {}", common::variant::name());
    // Tissue round T29: `SOLVER_DROP_PAIRS=a+b,c+d` builds the whole arm
    // with every pair kept apart as by default (`Near`, and with the fascia
    // every pair) less the named pairs, which then have neither contact nor
    // a law of their own.
    let dropped_names = std::env::var("SOLVER_DROP_PAIRS").unwrap_or_default();
    let dropped: Vec<(&str, &str)> = dropped_names
        .split(',')
        .filter_map(|pair| pair.split_once('+'))
        .map(|(a, b)| (a.trim(), b.trim()))
        .collect();
    let muscles = if dropped.is_empty() {
        MuscleContact::Near
    } else {
        println!("pairs left out: {dropped:?}");
        MuscleContact::NearExcept(&dropped)
    };
    let mut elbow = TissueElbow::new(
        &definition,
        &tissue,
        &Contact {
            bones: true,
            muscles,
        },
        // Tissue round 20: `TISSUE_FILLER=on|off`, as in `tissue_lift.rs`
        // (soft-tissue round ST1's filler, on by default).
        &BodySettings {
            filler: common::filler(true)?,
            // Lane S1: `TISSUE_VOLUME=aggregate|cube`.
            aggregate_volume: common::aggregate_volume(
                BodySettings::with_spacing(spacing).aggregate_volume,
            )?,
            // Tissue round T26: `TISSUE_TENDON_FORCE=whole|inserted`.
            internal_tendon_force: common::internal_tendon_force(
                BodySettings::with_spacing(spacing).internal_tendon_force,
            )?,
            // Tissue round T27:
            // `TISSUE_TENDON_LAW=force|measured|measured-internal`.
            tendon_law: common::tendon_law(BodySettings::with_spacing(spacing).tendon_law)?,
            // Tissue round T26 (task B): `TISSUE_MIN_FILL=F`.
            min_fill: common::min_fill(BodySettings::with_spacing(spacing).min_fill)?,
            // Lane F1: `TISSUE_FILL=exact|sampled`.
            fill: common::fill(BodySettings::with_spacing(spacing).fill)?,
            // Tissue round T29: `TISSUE_FASCIA=sleeve,septa,forearm,lacertus,
            // all,none` (tissue round 18's parts).
            fascia: common::fascia(BodySettings::with_spacing(spacing).fascia)?,
            // Tissue round T29: `TISSUE_ORIGIN_REACH=on|off`.
            bind_reach_origins: common::bind_reach_origins(
                BodySettings::with_spacing(spacing).bind_reach_origins,
            )?,
            // Tissue round T30: `TISSUE_INSERTION=anchor|nodes` and
            // `TISSUE_ANCHOR_STIFFNESS`.
            anchored_insertions: common::anchored_insertions(
                BodySettings::with_spacing(spacing).anchored_insertions,
            )?,
            anchor_stiffness: common::anchor_stiffness(
                BodySettings::with_spacing(spacing).anchor_stiffness,
            )?,
            ..BodySettings::with_spacing(spacing)
        },
        // Round P20: `TISSUE_PATH=force-tolerance=F` (newtons).
        // `SOLVER_ITERATIONS` allows each search more iterations (round 20:
        // the first balance with ECRB held by its tendon of origin).
        &SolveSettings {
            force_tolerance: common::solver::force_tolerance()?
                .unwrap_or(SolveSettings::default().force_tolerance),
            max_iterations: std::env::var("SOLVER_ITERATIONS")
                .ok()
                .and_then(|text| text.parse().ok())
                .unwrap_or(SolveSettings::default().max_iterations),
            ..SolveSettings::default()
        },
        ElbowSettings {
            load: 2.0,
            // Tissue round 15's line muscles; `line-muscles=omit` leaves
            // them out.
            line_muscles: common::solver::line_muscles()?,
            wrist: common::solver::wrist()?,
            forearm: common::solver::forearm()?,
            ..ElbowSettings::default()
        },
    )?;
    if std::env::var("TISSUE_TRACE").is_ok() {
        elbow.bodies.tissue.trace = Some(|line| println!("TRACE {line}"));
    }
    elbow.bodies.tissue.path = path()?;
    elbow.give_tissue_mass(&tissue_mass()?)?;
    elbow.give_tissue_damping(&common::solver::tissue_damping()?)?;
    elbow.balance_cap = common::solver::balance_cap()?;
    println!("built in {:.1} s", started.elapsed().as_secs_f64());
    // Tissue round T29: the nodes each body has bound, by link.
    for (index, info) in elbow.bodies.bodies.iter().enumerate() {
        if let Some(body) = elbow.bodies.tissue.body(index) {
            let mut by_link = std::collections::BTreeMap::<usize, usize>::new();
            for attachment in &body.attachments {
                *by_link.entry(attachment.link).or_default() += 1;
            }
            println!(
                "bound {}: {} of {} nodes, by link {by_link:?}",
                info.name,
                body.attachments.len(),
                body.solid.node_count()
            );
        }
    }
    let work = counters::snapshot();

    // The first balance from the shapes as built (issue I46: the builder
    // makes them free of overlap); `SOLVER_SETTLE` (stages) settles them
    // the old way instead.
    let phase = Instant::now();
    let (in_bone, in_muscle) = match std::env::var("SOLVER_SETTLE").ok() {
        Some(stages) => elbow.settle(stages.parse()?)?,
        None => elbow.start()?,
    };
    println!(
        "first balance in {:.1} s (overlap at the start {:.3} mm with bone, {:.3} mm between \
         muscles)",
        phase.elapsed().as_secs_f64(),
        in_bone * 1e3,
        in_muscle * 1e3,
    );
    let work = report_work(&work, "first");
    print_switching(&elbow);
    print_interfaces(&elbow)?;
    dump_elbow("settled", &elbow)?;
    if std::env::var("SOLVER_STOP").is_ok_and(|phase| phase == "first") {
        print_multigrid_log();
        return Ok(());
    }

    // Tissue round T28: the stored energy after the first balance, for the
    // samples' account of work.
    let stored_before = elbow.stored_energy()?;

    // Round SOLVE3: `SOLVER_SAMPLE=move:DEGREES:SECONDS` measures large
    // moves instead of the turn and the curl's first steps: from the first
    // balance the elbow is brought to DEGREES (one solve a degree, the
    // settings' turn step) while the bodies' activations go to the
    // committed curl's at SECONDS (its fast part, 0.70–1.20 s, where its
    // iterations peak), each solve of the curl's 5 ms; then the run stops.
    if let Some(sample) = std::env::var("SOLVER_SAMPLE")
        .ok()
        .and_then(|text| text.strip_prefix("move:").map(str::to_owned))
    {
        let (degrees, seconds) = sample
            .split_once(':')
            .ok_or("SOLVER_SAMPLE=move:DEGREES:SECONDS")?;
        let (degrees, seconds): (f64, f64) = (degrees.parse()?, seconds.parse()?);
        // Tissue round T27: `SOLVER_SAMPLE_RECORDING=FILE` takes the
        // activations from another curl recording than the committed one.
        let recording = match std::env::var("SOLVER_SAMPLE_RECORDING") {
            Ok(file) => Recording::from_bytes(&std::fs::read(file)?)?,
            Err(_) => Recording::from_bytes(RECORDED_CURL)?,
        };
        let frame = recording
            .frames
            .iter()
            .min_by(|a, b| {
                (a.time - seconds)
                    .abs()
                    .total_cmp(&(b.time - seconds).abs())
            })
            .ok_or("the recording has no frames")?;
        println!(
            "move sample: from {:.3}° to {degrees}°, activations of the curl at {:.3} s: {:?}",
            elbow.q.to_degrees(),
            frame.time,
            frame.activations
        );
        let phase = Instant::now();
        elbow.bring(degrees.to_radians(), &frame.activations, 0.005)?;
        println!(
            "moved to {degrees}° in {:.1} s ({} solves); the whole run {:.1} s",
            phase.elapsed().as_secs_f64(),
            elbow.solves,
            started.elapsed().as_secs_f64()
        );
        let work = report_work(&work, "move");
        print_switching(&elbow);
        dump_elbow("moved", &elbow)?;
        // The shape of brachialis against the humerus, read as the
        // ultrasound of `herbert1995` read it (elbow at 90°: 9.0 ± 2.0°
        // relaxed, 24.7 ± 2.4° at full effort, and thicker): with the arm's
        // own activations, not a maximal effort's.
        let shape_frame = common::shape::frame(&elbow.arm, &tissue, &elbow.bodies)?;
        let print_shape = |label: &str, elbow: &TissueElbow| -> TestResult {
            let index = elbow.bodies.body("brachialis").ok_or("no brachialis")?;
            let [sagittal, whole] = common::shape::pennation(&shape_frame, &elbow.bodies, index)
                .ok_or("no pennation")?;
            let (rest, now) = common::shape::mean_fibre_angle(&shape_frame, &elbow.bodies, index)
                .ok_or("no mean fibre")?;
            let across = |direction| {
                elbow
                    .bodies
                    .thickness(index, direction, (0.3, 0.7))
                    .map_or(f64::NAN, |t| t * 1e3)
            };
            println!(
                "shape {label}: brachialis's mean fibre to the humerus {:.1}° (reference {:.1}°); \
                 mean size of the angle {:.1}° sagittal (reference {:.1}°), {:.1}° whole \
                 mid-belly; {:.1} mm thick, {:.1} mm wide",
                now.to_degrees(),
                rest.to_degrees(),
                sagittal.1.to_degrees(),
                sagittal.0.to_degrees(),
                whole.1.to_degrees(),
                across(&shape_frame.anterior),
                across(&shape_frame.lateral)
            );
            Ok(())
        };
        // Tissue round T27: the bodies' moment and pulls there, and with
        // `SOLVER_SAMPLE_SCALES=S1,S2,…` again at the same angle with every
        // activation scaled by each factor in turn (the moment against
        // activation, from which the activation a moment needs is read).
        let print_moment = |label: &str, elbow: &TissueElbow, activations: &[f64]| -> TestResult {
            let (moment, pulls) = elbow.moment_and_pulls_now();
            println!(
                "sample {label}: elbow {:.4}°, bodies' moment {moment:.4} N·m, activations \
                 {activations:.4?}, pulls {pulls:.2?} N",
                elbow.q.to_degrees()
            );
            // Tissue round T28: the controller's line model in the same
            // state at the same activations, and the difference the
            // controller's estimate of the model's error follows.
            let (line_moment, line_pulls) = elbow.line_moment_and_pulls_now()?;
            // The part of the bodies' moment that their contact with the
            // bones gives (the rest is their attachments' and ties').
            let contact = elbow
                .load
                .as_ref()
                .map_or(0.0, |load| load.contact_joint_forces[elbow.elbow_coordinate()]);
            println!(
                "line {label}: line muscles' moment {line_moment:.4} N·m (bodies less lines \
                 {:.4} N·m), line pulls {line_pulls:.2?} N; the bodies' contact with bone \
                 {contact:.4} N·m of theirs",
                moment - line_moment
            );
            // Each body's fibres: mean normalised length, mean active share
            // at full activation, and its line muscle's normalised length.
            let fibres: Vec<String> = elbow
                .fibre_lengths_now()?
                .iter()
                .map(|[length, capacity, line, arm]| {
                    format!("{length:.3}/{capacity:.3}/{line:.3}/{:.1}mm", arm * 1e3)
                })
                .collect();
            println!("fibres {label}: {}", fibres.join(" "));
            println!("moments {label}: {:.4?} N·m", elbow.body_moments_now()?);
            print_shape(label, elbow)?;
            print_term_moments(label, elbow)?;
            Ok(())
        };
        // `SOLVER_SAMPLE_SETTLE=N:DT` holds each balance still for N more
        // solves of DT seconds first, so that the fibres' shortening and the
        // tissue's viscous branches die away (a hold, not the end of a
        // move); the moment after each is printed.
        let settle = sample_settle()?;
        let hold = |label: &str, elbow: &mut TissueElbow, activations: &[f64]| -> TestResult {
            if let Some((solves, step)) = settle {
                let (moment, _) = elbow.moment_and_pulls_now();
                println!("unsettled {label}: bodies' moment {moment:.4} N·m");
                for solve in 1..=solves {
                    elbow.bring(degrees.to_radians(), activations, step)?;
                    let (moment, _) = elbow.moment_and_pulls_now();
                    println!("settling {label} {solve}/{solves}: bodies' moment {moment:.4} N·m");
                }
            }
            print_moment(label, elbow, activations)
        };
        // Tissue round T28: `SOLVER_SAMPLE_ACTIVATIONS=A1,A2,…` (one per
        // body) holds these activations in place of the curl's.
        let base: Vec<f64> = match std::env::var("SOLVER_SAMPLE_ACTIVATIONS") {
            Ok(text) => {
                let given: Vec<f64> = text
                    .split(',')
                    .map(|s| s.trim().parse::<f64>())
                    .collect::<Result<_, _>>()?;
                if given.len() != frame.activations.len() {
                    return Err(format!(
                        "SOLVER_SAMPLE_ACTIVATIONS: {} activations for {} bodies",
                        given.len(),
                        frame.activations.len()
                    )
                    .into());
                }
                elbow.bring(degrees.to_radians(), &given, 0.005)?;
                given
            }
            Err(_) => frame.activations.clone(),
        };
        hold("x1", &mut elbow, &base)?;
        // Tissue round T28: `SOLVER_SAMPLE_PROBE=D` raises each body's
        // activation by D in turn from the held one, holds it as above, and
        // prints the moment: each body's share of the moment per unit of
        // activation, beside its line muscle's.
        if let Some(delta) = std::env::var("SOLVER_SAMPLE_PROBE")
            .ok()
            .map(|text| text.parse::<f64>())
            .transpose()?
        {
            let names: Vec<String> = elbow.bodies.bodies.iter().map(|b| b.name.clone()).collect();
            for (index, name) in names.iter().enumerate() {
                let mut probed = base.clone();
                probed[index] = (probed[index] + delta).min(1.0);
                elbow.bring(degrees.to_radians(), &probed, 0.005)?;
                hold(&format!("probe {name}"), &mut elbow, &probed)?;
            }
            elbow.bring(degrees.to_radians(), &base, 0.005)?;
            hold("x1 again", &mut elbow, &base)?;
        }
        let scales: Vec<f64> = match std::env::var("SOLVER_SAMPLE_SCALES") {
            Ok(text) => text
                .split(',')
                .map(|s| s.trim().parse::<f64>())
                .collect::<Result<_, _>>()?,
            Err(_) => Vec::new(),
        };
        let mut work = work;
        for scale in scales {
            let scaled: Vec<f64> = base.iter().map(|a| (a * scale).min(1.0)).collect();
            elbow.bring(degrees.to_radians(), &scaled, 0.005)?;
            hold(&format!("x{scale}"), &mut elbow, &scaled)?;
            work = report_work(&work, &format!("scale {scale}"));
        }
        print_energy(&elbow, stored_before)?;
        return Ok(());
    }

    // Tissue round T28: `SOLVER_SAMPLE=replay:FROM:TO` drives the bodies
    // along a stretch of the recording's own path: from the first balance
    // the elbow and the forearm are brought to the recording's pose at FROM
    // with its activations there (as the move sample), then placed at its
    // pose and activations every 5 ms from FROM to TO, each linearly
    // between the recording's frames, one solve of 5 ms each. No controller
    // and no skeleton dynamics: the tissue alone, with the curl's history
    // over the stretch. The bodies' moment is printed beside the
    // recording's at every frame; `SOLVER_SAMPLE_SETTLE=N:DT` then holds
    // the last pose still for N more solves of DT seconds, the moment after
    // each printed.
    if let Some(sample) = std::env::var("SOLVER_SAMPLE")
        .ok()
        .and_then(|text| text.strip_prefix("replay:").map(str::to_owned))
    {
        let (from, to) = sample
            .split_once(':')
            .ok_or("SOLVER_SAMPLE=replay:FROM:TO")?;
        let (from, to): (f64, f64) = (from.parse()?, to.parse()?);
        let recording = match std::env::var("SOLVER_SAMPLE_RECORDING") {
            Ok(file) => Recording::from_bytes(&std::fs::read(file)?)?,
            Err(_) => Recording::from_bytes(RECORDED_CURL)?,
        };
        let stored_before = replay(&mut elbow, &recording, from, to, work)?;
        print_energy(&elbow, stored_before)?;
        return Ok(());
    }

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
    let work = report_work(&work, "turning");
    print_switching(&elbow);
    dump_elbow("turned", &elbow)?;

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
            if let Err(error) = dump_elbow(&format!("step{taken}"), elbow) {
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
    report_work(&work, "steps");
    print_switching(&elbow);
    print_interfaces(&elbow)?;
    print_multigrid_log();
    // The energy ledger, when `TISSUE_PATH` names `ledger`.
    common::solver::write_ledger(&elbow.bodies.tissue)?;
    Ok(())
}

/// Tissue round T29: with `SOLVER_SAMPLE_TERMS` set, what turns each body
/// about the elbow's axis, term by term ([`TissueElbow::term_moments_now`]),
/// and each pair's contact force and depth in the last balance.
fn print_term_moments(label: &str, elbow: &TissueElbow) -> TestResult {
    if std::env::var("SOLVER_SAMPLE_TERMS").is_err() {
        return Ok(());
    }
    let names: Vec<String> = elbow.bodies.bodies.iter().map(|b| b.name.clone()).collect();
    let membranes: Vec<(usize, String)> = elbow
        .bodies
        .fascia
        .membranes
        .iter()
        .map(|m| (m.body, m.name.clone()))
        .collect();
    let name_of = |index: usize| -> String {
        names.get(index).cloned().unwrap_or_else(|| {
            membranes
                .iter()
                .find(|(body, _)| *body == index)
                .map_or_else(|| format!("body {index}"), |(_, name)| name.clone())
        })
    };
    // The bodies' names in place of their numbers ("body 3 against body 5").
    let named = |term: &str| -> String {
        let mut out = String::new();
        let mut words = term.split(' ').peekable();
        while let Some(word) = words.next() {
            let index = (word == "body")
                .then(|| words.peek().and_then(|next| next.parse::<usize>().ok()))
                .flatten();
            match index {
                Some(index) => {
                    words.next();
                    out.push_str(&name_of(index));
                }
                None => out.push_str(word),
            }
            out.push(' ');
        }
        out.trim_end().to_owned()
    };
    for (index, list) in elbow.term_moments_now()?.iter().enumerate() {
        if list.is_empty() {
            continue;
        }
        let total: f64 = list.iter().map(|t| t.moment).sum();
        println!(
            "terms {label} {}: {} entries, sum {total:+.4} N·m",
            name_of(index),
            list.len()
        );
        for term in list {
            if term.moment.abs() >= 1e-3 || term.force.norm() >= 0.5 {
                println!(
                    "term {label} {} | {} | {:+.4} N·m | {:.2} N",
                    name_of(index),
                    named(&term.term),
                    term.moment,
                    term.force.norm()
                );
            }
        }
    }
    // `SOLVER_SAMPLE_NODES=body_4_against_body_2,…` (terms' names as the
    // tissue gives them, by body numbers, `_` for a space): each node that
    // term pushes with over half a newton, where it is (in the world, and
    // its distance from the elbow's axis) and whether it is bound.
    if let Ok(wanted) = std::env::var("SOLVER_SAMPLE_NODES") {
        let (point, axis) = elbow.elbow_axis_now()?;
        for wanted in wanted.split(',') {
            let wanted = wanted.trim().replace('_', " ");
            for found in elbow.term_node_forces_now(&wanted)? {
                if found.force.norm() < 0.5 {
                    continue;
                }
                let offset = found.position - point;
                let radial = offset - axis * offset.dot(&axis);
                println!(
                    "node {label} {} | {} node {}{} | at ({:.1}, {:.1}, {:.1}) mm, {:.1} mm from \
                     the axis, {:+.1} mm along it | force {:.2} N ({:+.2}, {:+.2}, {:+.2}) | \
                     moment {:+.4} N·m",
                    named(&found.term),
                    name_of(found.body),
                    found.node,
                    if found.bound { " (bound)" } else { "" },
                    found.position.x * 1e3,
                    found.position.y * 1e3,
                    found.position.z * 1e3,
                    radial.norm() * 1e3,
                    offset.dot(&axis) * 1e3,
                    found.force.norm(),
                    found.force.x,
                    found.force.y,
                    found.force.z,
                    offset.cross(&found.force).dot(&axis),
                );
            }
        }
    }
    if let Some(load) = &elbow.load {
        for (index, body) in load.bodies.iter().enumerate() {
            for reaction in &body.bodies {
                if reaction.force.norm() >= 0.5 || reaction.deepest > 0.0 {
                    // The pressures its points carry: the largest, and the
                    // force they add up to over the areas they stand for.
                    let pressures = elbow.pair_pressures_now(index, reaction.other)?;
                    let largest = pressures.iter().map(|p| p.0).fold(0.0, f64::max);
                    let area: f64 = pressures.iter().map(|p| p.1).sum();
                    let carried: f64 = pressures.iter().map(|p| p.0 * p.1).sum();
                    println!(
                        "pair {label} {} on {} | {:.2} N | deepest {:.2} mm | {} points | {} \
                         pressed: largest {:.3} MPa, {:.1} mm² carrying {:.1} N",
                        name_of(index),
                        name_of(reaction.other),
                        reaction.force.norm(),
                        reaction.deepest * 1e3,
                        reaction.touching,
                        pressures.len(),
                        largest * 1e-6,
                        area * 1e6,
                        carried
                    );
                }
            }
        }
    }
    Ok(())
}

/// `SOLVER_SAMPLE_SETTLE=N:DT`, as `N` and `DT`, or `None` when unset.
fn sample_settle() -> Result<Option<(usize, f64)>, Box<dyn Error>> {
    match std::env::var("SOLVER_SAMPLE_SETTLE") {
        Ok(text) => {
            let (n, dt) = text
                .split_once(':')
                .ok_or("SOLVER_SAMPLE_SETTLE=SOLVES:SECONDS")?;
            Ok(Some((n.parse()?, dt.parse()?)))
        }
        Err(_) => Ok(None),
    }
}

/// The recording's pose (elbow, and forearm's rotation when it has one) and
/// activations at `time`, linearly between its frames.
fn recorded_at(recording: &Recording, time: f64) -> Result<(Vec<f64>, Vec<f64>), Box<dyn Error>> {
    let frames = &recording.frames;
    let after = frames
        .iter()
        .position(|frame| frame.time >= time - 1e-9)
        .ok_or("the recording ends before the time asked for")?;
    let b = &frames[after];
    let Some(a) = after.checked_sub(1).map(|i| &frames[i]) else {
        return Ok((b.q.clone(), b.activations.clone()));
    };
    let share = ((time - a.time) / (b.time - a.time)).clamp(0.0, 1.0);
    let blend = |x: &[f64], y: &[f64]| -> Vec<f64> {
        x.iter().zip(y).map(|(u, v)| u + (v - u) * share).collect()
    };
    Ok((blend(&a.q, &b.q), blend(&a.activations, &b.activations)))
}

/// Tissue round T28's replay (`SOLVER_SAMPLE=replay:FROM:TO`, see the
/// test): the bodies driven along the recording's pose and activations.
fn replay(
    elbow: &mut TissueElbow,
    recording: &Recording,
    from: f64,
    to: f64,
    work: Counts,
) -> Result<f64, Box<dyn std::error::Error>> {
    const STEP: f64 = 0.005;
    let names = elbow.coordinate_names();
    let column = |name: &str| recording.header.coordinates.iter().position(|c| c == name);
    let elbow_column = column(&names[elbow.elbow_coordinate()]).ok_or("no elbow in the recording")?;
    let forearm_column = column("forearm_pronation");
    let set_forearm = |elbow: &mut TissueElbow, pose: &[f64]| {
        if let (Some(column), Some(state)) = (forearm_column, elbow.forearm.as_mut()) {
            *state = [pose[column], 0.0];
        }
    };
    let (pose, activations) = recorded_at(recording, from)?;
    set_forearm(elbow, &pose);
    let phase = Instant::now();
    elbow.bring(pose[elbow_column], &activations, STEP)?;
    println!(
        "replay: brought to the recording's pose at {from:.3} s ({:.3}°) in {:.1} s ({} solves)",
        pose[elbow_column].to_degrees(),
        phase.elapsed().as_secs_f64(),
        elbow.solves
    );
    let work = report_work(&work, "replay-bring");
    // The account and the ledger from here: the replayed stretch alone.
    elbow.account = Default::default();
    if let Some(ledger) = elbow.bodies.tissue.ledger.as_mut() {
        ledger.clear();
    }
    let stored_before = elbow.stored_energy()?;
    let steps = ((to - from) / STEP).round() as usize;
    let phase = Instant::now();
    for step in 1..=steps {
        let time = from + step as f64 * STEP;
        let (pose, activations) = recorded_at(recording, time)?;
        set_forearm(elbow, &pose);
        elbow.place(pose[elbow_column], &activations, STEP)?;
        // Tissue round T30: `SOLVER_SAMPLE_DEPTHS=MM` prints, after every
        // step, each pair term deeper than MM millimetres by either measure:
        // a contact's penetration, and a shared interface's displacement
        // from its rest gap, pressed in and opened, beside what the load
        // reports as its depth (what the curl's contact check reads).
        if let Some(floor) = std::env::var("SOLVER_SAMPLE_DEPTHS")
            .ok()
            .and_then(|text| text.parse::<f64>().ok())
        {
            let names: Vec<String> = elbow
                .bodies
                .bodies
                .iter()
                .map(|body| body.name.clone())
                .collect();
            let mut depths = elbow.pair_depths_now()?;
            depths.sort_by(|x, y| y.reported.total_cmp(&x.reported));
            let largest = depths.first().map_or(0.0, |d| d.reported);
            let pressed = depths.iter().map(|d| d.pressed).fold(0.0, f64::max);
            let opened = depths.iter().map(|d| d.opened).fold(0.0, f64::max);
            println!(
                "depths {time:.3} s: the check's deepest {:.3} mm; deepest pressed {:.3} mm; \
                 widest opened {:.3} mm",
                1e3 * largest,
                1e3 * pressed,
                1e3 * opened
            );
            for depth in depths.iter().filter(|d| {
                1e3 * d
                    .reported
                    .max(d.pressed)
                    .max(d.opened)
                    .max(d.true_pressed)
                    .max(d.true_opened)
                    > floor
            }) {
                println!(
                    "depths {time:.3} s | {} on {} | {} | pressed {:.3} mm | opened {:.3} mm | \
                     reported {:.3} mm | true closest point: pressed {:.3} mm, opened {:.3} mm |",
                    names.get(depth.a).map_or("?", String::as_str),
                    names.get(depth.b).map_or("?", String::as_str),
                    depth.term,
                    1e3 * depth.pressed,
                    1e3 * depth.opened,
                    1e3 * depth.reported,
                    1e3 * depth.true_pressed,
                    1e3 * depth.true_opened
                );
            }
        }
        // At the recording's frames, the bodies' moment beside the curl's.
        if let Some(frame) = recording
            .frames
            .iter()
            .find(|frame| (frame.time - time).abs() < 0.5 * STEP)
        {
            let (moment, pulls) = elbow.moment_and_pulls_now();
            let (line_moment, _) = elbow.line_moment_and_pulls_now()?;
            let contact = elbow
                .load
                .as_ref()
                .map_or(0.0, |load| load.contact_joint_forces[elbow.elbow_coordinate()]);
            println!(
                "replay {time:.3} s: elbow {:.4}°, bodies' moment {moment:.4} N·m (the curl's \
                 {:.4}; contact with bone {contact:.4}), lines {line_moment:.4} N·m, pulls \
                 {pulls:.2?} N (the curl's {:.2?})",
                elbow.q.to_degrees(),
                frame.joint_forces[elbow_column],
                frame.pulls
            );
        }
    }
    println!(
        "replayed {from:.3}–{to:.3} s in {:.1} s ({steps} solves)",
        phase.elapsed().as_secs_f64()
    );
    let work = report_work(&work, "replay");
    if let Some((solves, dt)) = sample_settle()? {
        let (pose, activations) = recorded_at(recording, to)?;
        for solve in 1..=solves {
            elbow.place(pose[elbow_column], &activations, dt)?;
            let (moment, pulls) = elbow.moment_and_pulls_now();
            println!(
                "replay held {solve}/{solves} ({:.3} s after): bodies' moment {moment:.4} N·m, \
                 pulls {pulls:.2?} N",
                solve as f64 * dt
            );
        }
        report_work(&work, "replay-hold");
    }
    Ok(stored_before)
}

/// Tissue round T28: the samples' account of work since the first balance
/// (the fibres' work and the stored energy's gain, as the curl prints
/// them; placed by hand, the skeleton's share is the bones' work in the
/// ledger), and the tissue's energy ledger when `TISSUE_PATH` names
/// `ledger`.
fn print_energy(elbow: &TissueElbow, stored_before: f64) -> TestResult {
    let stored = elbow.stored_energy()? - stored_before;
    println!(
        "sample account: the active fibres delivered {:.4} J; the passive structures and \
         contacts gained {stored:.4} J; the bodies did {:.4} J on the skeleton",
        elbow.account.fibres, elbow.account.on_skeleton
    );
    common::solver::write_ledger(&elbow.bodies.tissue)?;
    Ok(())
}

/// Per permanent interface (`TISSUE_PATH=interfaces=…`, round P10): the
/// rest gaps as paired (round P13: zero on shared surfaces) and, in the
/// present shape, the largest slip, pressure and change of gap.
fn print_interfaces(elbow: &TissueElbow) -> TestResult {
    let tissue = &elbow.bodies.tissue;
    let name = |i: usize| {
        elbow
            .bodies
            .bodies
            .get(i)
            .map_or_else(|| format!("body {i}"), |b| b.name.clone())
    };
    for (a, b, gaps) in tissue.interface_rest_gaps() {
        let area: f64 = gaps.iter().map(|g| g.1).sum();
        let within = |limit: f64| {
            gaps.iter()
                .filter(|g| g.0.abs() <= limit)
                .map(|g| g.1)
                .sum::<f64>()
                / area.max(1e-30)
        };
        let largest = gaps.iter().map(|g| g.0.abs()).fold(0.0, f64::max);
        println!(
            "interface {} / {}: {} points, {:.1} cm²; rest gap within 1 µm on {:.1} % of the area, \
             within 0.1 mm on {:.1} %, largest {:.3} mm",
            name(a),
            name(b),
            gaps.len(),
            area * 1e4,
            100.0 * within(1e-6),
            100.0 * within(1e-4),
            largest * 1e3
        );
    }
    for (a, b, tractions) in tissue.interface_tractions()? {
        let most = |f: &dyn Fn(&biomech::tissue::interface::InterfaceTraction) -> f64| {
            tractions.iter().map(f).fold(0.0, f64::max)
        };
        println!(
            "interface {} / {} now: largest slip {:.2} mm, pressure {:.0} Pa, |g − g₀| {:.3} mm",
            name(a),
            name(b),
            most(&|t| t.slip.norm()) * 1e3,
            most(&|t| t.pressure.abs()),
            most(&|t| t.gap.abs()) * 1e3
        );
    }
    Ok(())
}

/// The points that switched in and out of contact since the last call,
/// contact by contact (`TISSUE_PATH=switching` or `semismooth`, round P7).
fn print_switching(elbow: &TissueElbow) {
    let bodies: Vec<String> = elbow.bodies.bodies.iter().map(|b| b.name.clone()).collect();
    for line in common::solver::switching(&bodies, &elbow.bodies.obstacles) {
        println!("{line}");
    }
    for line in common::solver::why(&bodies) {
        println!("{line}");
    }
}

/// A summary of the multigrid's solves (`TISSUE_PATH=multigrid` or
/// `multigrid-shadow`, round P4): for the exact and the positive stiffness,
/// the solves, the failed setups, the truncated iterations, the iterations,
/// the counted work and the times; in the shadow mode also the direct
/// solves' time and the answers' difference. Nothing when neither is on.
fn print_multigrid_log() {
    let records = biomech::tissue::multigrid::record::take();
    if records.is_empty() {
        return;
    }
    for positive in [false, true] {
        let set: Vec<_> = records.iter().filter(|r| r.positive == positive).collect();
        if set.is_empty() {
            continue;
        }
        let count = set.len() as f64;
        let failed = set.iter().filter(|r| r.setup_error.is_some()).count();
        let truncated = set.iter().filter(|r| r.truncated).count();
        let unconverged = set
            .iter()
            .filter(|r| r.setup_error.is_none() && !r.truncated && !r.converged)
            .count();
        let iterations: usize = set.iter().map(|r| r.iterations).sum();
        let flops: f64 = set
            .iter()
            .map(|r| r.cycle_flops * (r.iterations + 1) as f64)
            .sum();
        let setup: f64 = set.iter().map(|r| r.setup_seconds).sum();
        let solve: f64 = set.iter().map(|r| r.solve_seconds).sum();
        let direct: f64 = set.iter().filter_map(|r| r.direct_seconds).sum();
        let mut differences: Vec<f64> = set
            .iter()
            .filter_map(|r| r.difference_from_direct)
            .collect();
        differences.sort_by(f64::total_cmp);
        let coordinates = set.iter().map(|r| r.coordinates).max().unwrap_or(0);
        let bytes = set.iter().map(|r| r.bytes).max().unwrap_or(0);
        let complexity = set.iter().map(|r| r.operator_complexity).sum::<f64>() / count;
        let tolerance = set.iter().map(|r| r.tolerance).sum::<f64>() / count;
        println!(
            "multigrid, {} stiffness: {} solves (up to {coordinates} coordinates), {failed} \
             setups failed, {truncated} truncated, {unconverged} not converged; {iterations} \
             iterations ({:.1} a solve), mean tolerance {tolerance:.2e}; {flops:.3e} flops in the \
             cycles, operator complexity {complexity:.2}, up to {:.1} MB; setup {setup:.1} s, \
             iterations {solve:.1} s; direct {direct:.1} s; difference from direct: median \
             {:.1e}, largest {:.1e}",
            if positive { "positive" } else { "exact" },
            set.len(),
            iterations as f64 / count,
            bytes as f64 / 1e6,
            differences
                .get(differences.len() / 2)
                .copied()
                .unwrap_or(f64::NAN),
            differences.last().copied().unwrap_or(f64::NAN),
        );
        // Shadow mode: whether the multigrid saw what the factorisation saw
        // (a failed setup or a truncated iteration standing for a failed
        // factorisation).
        let mut agreement = [[0usize; 2]; 2];
        for record in &set {
            if let Some(direct_ok) = record.direct_succeeded {
                let multigrid_ok = record.setup_error.is_none() && !record.truncated;
                agreement[usize::from(direct_ok)][usize::from(multigrid_ok)] += 1;
            }
        }
        if agreement.iter().flatten().sum::<usize>() > 0 {
            let entries: Vec<usize> = set
                .iter()
                .filter(|r| r.setup_error.is_none())
                .map(|r| r.nonzeros)
                .collect();
            println!(
                "  factorised and multigrid went on {}, factorisation failed and multigrid \
                 stopped {}, factorised but multigrid stopped {}, factorisation failed but \
                 multigrid went on {}; mean stored entries {:.0}",
                agreement[1][1],
                agreement[0][0],
                agreement[1][0],
                agreement[0][1],
                entries.iter().sum::<usize>() as f64 / entries.len().max(1) as f64
            );
        }
    }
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
        ..ElbowOptions::cadaver()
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
    compare_recordings()
}

/// How far two states written by `measure_the_curl_setup_and_its_first_steps`
/// (`SOLVER_DUMP`) are apart: for each body the largest and the median
/// distance between its nodes, and the differences of the stored energy,
/// the joint force and the deepest contacts (`SOLVER_STATES=a.txt,b.txt`).
/// Two ways of reaching the balance that reach the same one differ by about
/// what the force tolerance allows (issue I46).
#[test]
#[ignore = "compares two state files named in SOLVER_STATES"]
fn compare_two_states() -> TestResult {
    let names = std::env::var("SOLVER_STATES")?;
    let (first, second) = names
        .split_once(',')
        .ok_or("SOLVER_STATES: two files, separated by a comma")?;
    let read = |path: &str| -> Result<Vec<String>, Box<dyn Error>> {
        Ok(std::fs::read_to_string(path)?
            .lines()
            .map(str::to_string)
            .collect())
    };
    let (a, b) = (read(first)?, read(second)?);
    if a.len() != b.len() {
        return Err(format!("{} and {} lines", a.len(), b.len()).into());
    }
    let mut by_body: std::collections::BTreeMap<usize, Vec<f64>> = Default::default();
    let numbers = |line: &str| -> Vec<f64> {
        line.split_whitespace()
            .filter_map(|word| word.parse::<f64>().ok())
            .collect()
    };
    for (x, y) in a.iter().zip(&b) {
        let (u, v) = (numbers(x), numbers(y));
        let is_node = x
            .split_whitespace()
            .next()
            .is_some_and(|word| word.parse::<usize>().is_ok());
        if is_node && u.len() == 4 && v.len() == 4 {
            let distance =
                ((u[1] - v[1]).powi(2) + (u[2] - v[2]).powi(2) + (u[3] - v[3]).powi(2)).sqrt();
            by_body.entry(u[0] as usize).or_default().push(distance);
        } else if x != y {
            println!("{x}\n{y}");
        }
    }
    println!("| body | nodes | largest distance | median | nodes more than 0.01 mm apart |");
    println!("|---|---|---|---|---|");
    let mut largest = 0.0_f64;
    for (body, mut distances) in by_body {
        distances.sort_by(f64::total_cmp);
        let most = distances.last().copied().unwrap_or(0.0);
        largest = largest.max(most);
        println!(
            "| {body} | {} | {:.6} mm | {:.6} mm | {} |",
            distances.len(),
            most * 1e3,
            distances[distances.len() / 2] * 1e3,
            distances.iter().filter(|&&d| d > 1e-5).count()
        );
    }
    println!("largest node distance {:.6} mm", largest * 1e3);
    Ok(())
}

fn compare_recordings() -> TestResult {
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
        let mut in_frame: f64 = 0.0;
        for (p, r) in x.surfaces.iter().zip(&y.surfaces) {
            for (u, v) in p.iter().zip(r) {
                in_frame = (u - v).norm().max(in_frame);
            }
        }
        surface = in_frame.max(surface);
        // `SOLVER_EACH_FRAME` prints the differences frame by frame.
        if std::env::var("SOLVER_EACH_FRAME").is_ok() {
            println!(
                "  {:.3} s: angle {:+.4}°, joint force {:+.4} N·m, surface {:.3} mm",
                x.time,
                (y.q[0] - x.q[0]).to_degrees(),
                y.joint_forces[0] - x.joint_forces[0],
                in_frame * 1e3
            );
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
        // Where the surfaces differ at the end, body by body.
        for ((body, p), r) in a.header.bodies.iter().zip(&x.surfaces).zip(&y.surfaces) {
            let mut distances: Vec<f64> = p.iter().zip(r).map(|(u, v)| (u - v).norm()).collect();
            distances.sort_by(f64::total_cmp);
            if let Some(most) = distances.last() {
                println!(
                    "  last frame, {}: largest {:.3} mm, median {:.3} mm",
                    body.name,
                    most * 1e3,
                    distances[distances.len() / 2] * 1e3
                );
            }
        }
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
