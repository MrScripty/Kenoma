//! The arm's muscles as deformable bodies, one at a time, beside their line
//! muscles: acceptance claim A7 of the plan.
//!
//! The measurement is the ignored test at the end. Run it in an optimised
//! build with several threads (about an hour):
//!
//! ```text
//! cargo test -p biomech_arm --release --test tissue_muscles -- --ignored --nocapture measure
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::time::Instant;

use biomech::model::Tendon;
use biomech::multibody::Multibody;
use biomech::tissue::contact::RigidObstacle;
use biomech::tissue::coupled::{CoupledError, TissueLoad};
use biomech::tissue::overlap::surface_samples;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{
    line_definition, line_peak_force, BodySettings, Contact, SolveSettings, TissueArm,
};
use biomech_arm::tissue_definition::{AttachedTo, TissueDefinition};
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::TestResult;
use nalgebra::DVector;

/// Every joint but the elbow, held in the atlas pose.
const HELD: [&str; 6] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "forearm_pronation",
    "wrist_flexion",
    "wrist_deviation",
];

/// The lowest activation a muscle is given. With none at all a muscle that
/// is shorter than its fibres' slack length has no tension and no definite
/// shape; the line model's controller keeps the same kind of floor (0.01).
const RESTING: f64 = 0.02;

/// Largest change of activation in one time step of a measurement.
const ACTIVATION_STEP: f64 = 0.025;

/// Deepest penetration of a contact point into bone that is accepted, in
/// metres. Contact is a penalty, so some depth goes with any pressure; the
/// atlas itself draws these muscles up to 1.8 mm inside the bones away from
/// their attachments.
const PENETRATION_TOLERANCE: f64 = 0.001;

/// The arm with only its elbow free and only the line muscles `muscles`,
/// their peak forces computed from the atlas volumes.
fn elbow_arm(tissue: &TissueDefinition, muscles: &[&str]) -> Result<Arm, Box<dyn Error>> {
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let definition = line_definition(&definition, tissue, muscles)?.holding(&HELD);
    Ok(Arm::assemble(definition, Tendon::Stretchy)?)
}

fn elbow(degrees: f64) -> DVector<f64> {
    DVector::from_element(1, degrees.to_radians())
}

/// One muscle in one pose at one activation, body beside line.
#[derive(Clone, Debug)]
struct Case {
    angle: f64,
    activation: f64,
    /// Change of the body's volume from its reference shape.
    volume_change: f64,
    /// Smallest and largest volume ratio of any cube.
    cube_range: (f64, f64),
    /// Pull of the body on the bone of its insertion, and its elbow moment.
    body_force: f64,
    body_moment: f64,
    /// The line muscle with a tendon that stretches, at rest in this pose.
    line_force: f64,
    line_moment: f64,
    line_norm_length: f64,
    /// Deepest penetration of a contact point, and of any surface point,
    /// into a bone, in metres.
    deepest_contact: f64,
    deepest_any: f64,
    /// Change of the body's force over the last relaxing step.
    drift: f64,
    steps: usize,
    iterations: usize,
}

/// Deepest penetration of body `index`'s surface into any obstacle, in
/// metres: at every vertex and every triangle's centre, attachment zones
/// included, whether or not the point takes part in contact.
fn deepest_any(
    arm: &Arm,
    bodies: &TissueArm,
    index: usize,
    q: &DVector<f64>,
) -> Result<f64, Box<dyn Error>> {
    let kinematics = arm.model.skeleton().kinematics(q)?;
    let mut deepest = 0.0_f64;
    for obstacle in bodies.tissue.obstacles() {
        let placed = RigidObstacle {
            distance: &obstacle.distance,
            rotation: *kinematics.rotation(obstacle.link)?,
            translation: *kinematics.origin(obstacle.link)?,
        };
        for point in surface_samples(
            &bodies.tissue.surface_positions(index),
            &bodies.bodies[index].triangles,
        ) {
            if let Some((distance, _, _)) = placed.distance_at(&point) {
                deepest = deepest.max(-distance);
            }
        }
    }
    Ok(deepest)
}

/// Pull of body `index` on the bone of its insertion, in newtons.
fn insertion_pull(bodies: &TissueArm, index: usize, load: &TissueLoad) -> f64 {
    let link = bodies.bodies[index].insertion_link;
    load.bodies[index]
        .attachments
        .iter()
        .filter(|entry| Some(entry.link) == link)
        .map(|entry| entry.force.norm())
        .sum()
}

/// One time step of `time_step` seconds that takes the single body of
/// `bodies` from elbow angle and activation `from` to `to` (degrees); in two
/// halves, each again if need be, when the tissue's search fails. Returns
/// the load after the step and the number of solves it took.
fn advance(
    bodies: &mut TissueArm,
    skeleton: &Multibody,
    from: (f64, f64),
    to: (f64, f64),
    time_step: f64,
    halvings_left: usize,
) -> Result<(TissueLoad, usize), CoupledError> {
    match bodies
        .tissue
        .step(skeleton, &elbow(to.0), &[vec![to.1]], time_step)
    {
        Err(CoupledError::NotConverged { .. }) if halvings_left > 0 => {
            let middle = (0.5 * (from.0 + to.0), 0.5 * (from.1 + to.1));
            let half = 0.5 * time_step;
            let (_, first) = advance(bodies, skeleton, from, middle, half, halvings_left - 1)?;
            let (load, second) = advance(bodies, skeleton, middle, to, half, halvings_left - 1)?;
            Ok((load, first + second))
        }
        other => other.map(|load| (load, 1)),
    }
}

/// Builds the muscle `name` alone on cubes of edge `spacing`, with the
/// bones as obstacles, and measures it at each of `angles` (degrees of
/// elbow flexion, rising from the atlas pose) and `activations` (rising).
///
/// The body is taken from state to state in small time steps, never by one
/// solve: the pose by a degree per 10 ms, the activation by at most 0.025
/// per 10 ms; then it is left to settle in steps of 50 ms until its pull
/// changes by less than a thousandth in a step (or for 1 s). Larger changes
/// per step cost many more iterations of the search, and can stop it.
fn measure(
    tissue: &TissueDefinition,
    name: &str,
    spacing: f64,
    angles: &[f64],
    activations: &[f64],
    mut inspect: impl FnMut(&Arm, &TissueArm, &Case, &TissueLoad),
) -> Result<(TissueArm, Vec<Case>), Box<dyn Error>> {
    let arm = elbow_arm(tissue, &[name])?;
    let skeleton = arm.model.skeleton();
    let mut bodies = TissueArm::build(
        &arm,
        tissue,
        &[name],
        &Contact::all(),
        &BodySettings::with_spacing(spacing),
        &SolveSettings {
            // `TISSUE_ITERATIONS` allows each search more iterations.
            max_iterations: std::env::var("TISSUE_ITERATIONS")
                .ok()
                .and_then(|text| text.parse().ok())
                .unwrap_or(SolveSettings::default().max_iterations),
            ..SolveSettings::default()
        },
    )?;
    let line = bodies.bodies[0].line;
    let path = &arm.model.muscles()[line.index].path;
    let mut angle = arm.reference_pose()[0].to_degrees();
    let mut activation = RESTING;
    let (start_overlap, _, _) = bodies.settle(skeleton, &elbow(angle), &[activation], 5)?;
    println!(
        "{name} at {:.0} mm: {} nodes; overlap with bone at the start {:.2} mm (outside the \
         attachment zones)",
        spacing * 1e3,
        bodies.bodies[0].facts.nodes,
        start_overlap * 1e3
    );
    let mut cases = Vec::new();
    for &target in angles {
        // Turn the elbow a degree at a time.
        let turns = ((target - angle).abs().ceil() as usize).max(1);
        let from = angle;
        for turn in 1..=turns {
            let next = from + (target - from) * turn as f64 / turns as f64;
            advance(
                &mut bodies,
                skeleton,
                (angle, activation),
                (next, activation),
                0.01,
                3,
            )
            .map_err(|error| format!("{name}: turning to {next:.1}°: {error}"))?;
            angle = next;
        }
        let q = elbow(angle);
        for &wanted in activations {
            let (mut steps, mut iterations) = (0, 0);
            let from = activation;
            let mut load = None;
            let ramps = (((wanted - from).abs() / ACTIVATION_STEP).ceil() as u32).max(1);
            for ramp in 1..=ramps {
                let next = from + (wanted - from) * f64::from(ramp) / f64::from(ramps);
                let (found, solves) = advance(
                    &mut bodies,
                    skeleton,
                    (angle, activation),
                    (angle, next),
                    0.01,
                    3,
                )
                .map_err(|error| {
                    format!("{name}: at {angle:.1}°, raising the activation to {next:.3}: {error}")
                })?;
                activation = next;
                iterations += found.bodies[0].solve.iterations;
                steps += solves;
                load = Some(found);
            }
            let mut load = load.ok_or("no step")?;
            let mut pull = insertion_pull(&bodies, 0, &load);
            let mut drift = f64::INFINITY;
            for _ in 0..20 {
                // In halves, when a step's search fails, as the steps before.
                let (found, solves) = advance(
                    &mut bodies,
                    skeleton,
                    (angle, activation),
                    (angle, activation),
                    0.05,
                    3,
                )
                .map_err(|error| {
                    format!("{name}: held at {angle:.1}° and activation {activation:.3}: {error}")
                })?;
                load = found;
                iterations += load.bodies[0].solve.iterations;
                steps += solves;
                let now = insertion_pull(&bodies, 0, &load);
                drift = (now - pull).abs() / now.abs().max(1e-9);
                pull = now;
                if drift < 1e-3 {
                    break;
                }
            }
            let state = path.state(skeleton, &q)?;
            let hill = line.parameters.equilibrium(state.length, 0.0, activation)?;
            let volume = bodies.tissue.volumes(&[vec![activation]])?[0];
            cases.push(Case {
                angle,
                activation,
                volume_change: volume.total - 1.0,
                cube_range: volume.element_range,
                body_force: pull,
                body_moment: load.joint_forces[0],
                line_force: hill.tendon_force,
                line_moment: state.moment_arms[0] * hill.tendon_force,
                line_norm_length: hill.norm_fiber_length,
                deepest_contact: load.deepest_in_obstacle,
                deepest_any: deepest_any(&arm, &bodies, 0, &q)?,
                drift,
                steps,
                iterations,
            });
            if let Some(case) = cases.last() {
                inspect(&arm, &bodies, case, &load);
            }
        }
        // Relax again before the elbow turns further.
        let from = activation;
        let ramps = (((RESTING - from).abs() / ACTIVATION_STEP).ceil() as u32).max(1);
        for ramp in 1..=ramps {
            let next = from + (RESTING - from) * f64::from(ramp) / f64::from(ramps);
            advance(
                &mut bodies,
                skeleton,
                (angle, activation),
                (angle, next),
                0.01,
                3,
            )
            .map_err(|error| format!("{name}: at {angle:.1}°, relaxing to {next:.3}: {error}"))?;
            activation = next;
        }
    }
    Ok((bodies, cases))
}

fn print_cases(name: &str, spacing: f64, cases: &[Case]) {
    println!(
        "| muscle | cube | elbow | activation | volume change | cube volume ratios | body pull | \
         line pull | body ÷ line | body moment | line moment | moment body ÷ line | line norm. \
         fibre length | deepest in bone (contact points) | deepest in bone (any point) | drift \
         in the last step | steps | iterations |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for case in cases {
        println!(
            "| {name} | {:.0} mm | {:.1}° | {:.2} | {:+.3} % | {:.3}–{:.3} | {:.1} N | {:.1} N | \
             {:.3} | {:+.2} N·m | {:+.2} N·m | {:.3} | {:.3} | {:.2} mm | {:.2} mm | {:.1e} | {} | \
             {} |",
            spacing * 1e3,
            case.angle,
            case.activation,
            100.0 * case.volume_change,
            case.cube_range.0,
            case.cube_range.1,
            case.body_force,
            case.line_force,
            case.body_force / case.line_force,
            case.body_moment,
            case.line_moment,
            case.body_moment / case.line_moment,
            case.line_norm_length,
            1e3 * case.deepest_contact,
            1e3 * case.deepest_any,
            case.drift,
            case.steps,
            case.iterations
        );
    }
}

#[test]
fn the_tissue_definition_belongs_to_the_arm() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    assert_eq!(tissue.arm, definition.name);
    assert_eq!(tissue.muscles.len(), 9);
    for muscle in &tissue.muscles {
        let line = definition
            .muscles
            .iter()
            .find(|line| line.name == muscle.name)
            .ok_or_else(|| format!("the arm has no muscle `{}`", muscle.name))?;
        // The stored volume is the one the surface encloses.
        let enclosed = muscle.surface.mesh()?.signed_volume();
        assert!(
            (enclosed / muscle.volume - 1.0).abs() < 1e-6,
            "{}",
            muscle.name
        );
        // Peak force of the line muscle from that volume: the specific
        // tension times the physiological cross-section.
        let force = line_peak_force(&tissue, muscle, line.optimal_fibre_length);
        assert!(
            (force - 508_000.0 * enclosed / line.optimal_fibre_length).abs() < 1e-6 * force,
            "{}",
            muscle.name
        );
        // The arm definition's own peak force follows the same rule, on the
        // surface before its coordinates were rounded for the tissue file.
        assert!(
            (line.peak_force / force - 1.0).abs() < 1e-4,
            "{}: the arm definition says {} N, the atlas volume gives {force} N",
            muscle.name,
            line.peak_force
        );
        for end in [&muscle.origin, &muscle.insertion] {
            if let AttachedTo::Bone { body, .. } = &end.on {
                assert!(definition.bodies.iter().any(|known| &known.name == body));
            }
        }
    }
    // Together the nine surfaces enclose the 690 cm³ the plan's ledger
    // records for these muscles (biceps 169.5, brachialis 76.7,
    // brachioradialis 79.1, triceps 327.3, plus pronator teres and the
    // long radial wrist extensor).
    let total: f64 = tissue.muscles.iter().map(|muscle| muscle.volume).sum();
    assert!((total * 1e6 - 690.0).abs() < 1.0, "{} cm³", total * 1e6);
    // Reading a definition of another schema, or a broken one, is refused.
    let mut other = tissue.clone();
    other.schema += 1;
    assert!(TissueDefinition::from_json(&serde_json::to_string(&other)?).is_err());
    let mut broken = tissue.clone();
    broken.muscles[0].origin.vertices.push(1_000_000);
    assert!(broken.check().is_err());
    let mut open = tissue;
    open.muscles[0].surface.triangles.pop();
    assert!(open.check().is_err());
    Ok(())
}

#[test]
fn the_bodies_build_the_same_way_every_time() -> TestResult {
    // All nine elbow muscles on 8 mm cubes, with the bones and each other
    // as obstacles: built twice, identical; each body has the volume its
    // surface encloses to within 5 % (the thin pronator teres, 12 cm³, is
    // 4 % over on cubes this coarse; at 5 mm every body is within 1.4 %),
    // is bound at both ends (or tied, for the short head of biceps) and
    // comes within a cube of at least one neighbour.
    let tissue = TissueDefinition::atlas()?;
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let arm = elbow_arm(&tissue, &names)?;
    let settings = BodySettings::with_spacing(0.008);
    let started = Instant::now();
    let build = || {
        TissueArm::build(
            &arm,
            &tissue,
            &[],
            &Contact::all(),
            &settings,
            &SolveSettings::default(),
        )
    };
    let (first, second) = (build()?, build()?);
    let seconds = started.elapsed().as_secs_f64() / 2.0;
    assert_eq!(first.bodies.len(), 9);
    assert_eq!(first.obstacles, ["humerus", "ulna", "radius"]);
    assert_eq!(first.pairs, second.pairs);
    let mut nodes = 0;
    for (index, body) in first.bodies.iter().enumerate() {
        assert_eq!(
            first.tissue.positions(index),
            second.tissue.positions(index)
        );
        assert_eq!(body.facts, second.bodies[index].facts);
        assert!(
            (body.facts.volume_ratio - 1.0).abs() < 0.05,
            "{}: lattice volume over atlas volume {}",
            body.name,
            body.facts.volume_ratio
        );
        assert!(body.facts.origin_nodes > 0, "{}", body.name);
        assert_eq!(
            body.facts.insertion_nodes == 0,
            body.name == "biceps_short",
            "{}",
            body.name
        );
        assert!(
            first.pairs.iter().any(|&(a, b)| a == index || b == index),
            "{} touches no other muscle",
            body.name
        );
        assert!(body.facts.belly > 0.03, "{}", body.name);
        nodes += body.facts.nodes;
    }
    // The short head joins the long head: one group holds every body.
    assert_eq!(first.tissue.group_count(), 1);
    println!(
        "nine bodies, {nodes} nodes, {} pairs in contact, built in {seconds:.1} s",
        first.pairs.len()
    );
    Ok(())
}

#[test]
fn a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone() -> TestResult {
    // The long head of triceps on 8 mm cubes, in the atlas pose and with
    // the elbow at 60°, relaxed and half active. A short version of the
    // measurement below, which gives the whole table at two spacings.
    let tissue = TissueDefinition::atlas()?;
    let (bodies, cases) = measure(
        &tissue,
        "triceps_long",
        0.008,
        &[11.9, 60.0],
        &[RESTING, 0.5],
        |_, _, _, _| {},
    )?;
    assert_eq!(cases.len(), 4);
    for case in &cases {
        assert!(
            case.volume_change.abs() < 0.02,
            "volume changed by {}",
            case.volume_change
        );
        assert!(
            case.deepest_contact < PENETRATION_TOLERANCE,
            "{} m inside bone",
            case.deepest_contact
        );
        assert!(case.drift < 1e-3, "still drifting by {}", case.drift);
        // The elbow moment is an extending one, like the line muscle's.
        assert!(case.body_moment < 0.0 && case.line_moment < 0.0);
    }
    // Half active, the body pulls several times as hard as relaxed, and
    // harder at 60° (fibres nearer their optimal length) than in the atlas
    // pose, as the line muscle does.
    assert!(cases[1].body_force > 5.0 * cases[0].body_force);
    assert!(cases[3].body_force > cases[1].body_force);
    assert!(cases[3].line_force > cases[1].line_force);
    // The body is still weaker than the line muscle, though each station of
    // its belly is as strong as the line muscle (`biomech::tissue::belly`):
    // half active it pulls 0.63 of the line muscle's pull in the atlas pose
    // and 0.72 at 60°. Between 0.4 and 0.9; the measurements below give the
    // whole table and where the rest is lost.
    for case in [&cases[1], &cases[3]] {
        let ratio = case.body_force / case.line_force;
        assert!(ratio > 0.4 && ratio < 0.9, "body over line {ratio}");
    }
    print_cases("triceps_long", 0.008, &cases);
    println!(
        "κ {:.3}, tendon strain at peak force {:.4}",
        bodies.bodies[0].facts.length_gain, bodies.bodies[0].facts.tendon_strain
    );
    Ok(())
}

/// The measurement behind acceptance claim A7; see the top of the file for
/// how to run it. Each muscle is measured alone at two lattice spacings, in
/// the atlas pose and at 50° and 90° of elbow flexion, at three activations.
#[test]
#[ignore = "a measurement that takes about an hour"]
fn measure_single_muscles_beside_their_line_muscles() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    // `TISSUE_MUSCLES` (names separated by commas) measures other muscles
    // than the three of the claim.
    let chosen = std::env::var("TISSUE_MUSCLES")
        .unwrap_or_else(|_| "biceps_long,brachialis,triceps_long".into());
    let muscles: Vec<&str> = chosen.split(',').map(str::trim).collect();
    let spacings = [0.008, 0.005];
    let angles = [11.9, 50.0, 90.0];
    let activations = [RESTING, 0.5, 1.0];
    type Outcome = Result<(Vec<Case>, f64, usize), String>;
    let mut outcomes: Vec<(usize, usize, Outcome)> = Vec::new();
    std::thread::scope(|scope| {
        let mut running = Vec::new();
        for (m, name) in muscles.iter().enumerate() {
            for (s, &spacing) in spacings.iter().enumerate() {
                let tissue = &tissue;
                running.push((
                    m,
                    s,
                    scope.spawn(move || -> Outcome {
                        let started = Instant::now();
                        let (bodies, cases) = measure(
                            tissue,
                            name,
                            spacing,
                            &angles,
                            &activations,
                            |_, _, _, _| {},
                        )
                        .map_err(|error| error.to_string())?;
                        Ok((
                            cases,
                            started.elapsed().as_secs_f64(),
                            bodies.bodies[0].facts.nodes,
                        ))
                    }),
                ));
            }
        }
        for (m, s, handle) in running {
            let outcome = handle
                .join()
                .unwrap_or_else(|_| Err("the measurement panicked".into()));
            outcomes.push((m, s, outcome));
        }
    });
    let mut failures = Vec::new();
    for (m, s, outcome) in &outcomes {
        match outcome {
            Ok((cases, seconds, nodes)) => {
                print_cases(muscles[*m], spacings[*s], cases);
                let steps: usize = cases.iter().map(|case| case.steps).sum();
                let iterations: usize = cases.iter().map(|case| case.iterations).sum();
                println!(
                    "{} at {:.0} mm: {nodes} nodes, {seconds:.0} s in all; {steps} measuring \
                     steps, {:.1} iterations a step\n",
                    muscles[*m],
                    spacings[*s] * 1e3,
                    iterations as f64 / steps.max(1) as f64
                );
                for case in cases {
                    if case.volume_change.abs() >= 0.02 {
                        failures.push(format!(
                            "{} at {:.0} mm, {:.0}°, activation {}: volume changed by {:.3}",
                            muscles[*m],
                            spacings[*s] * 1e3,
                            case.angle,
                            case.activation,
                            case.volume_change
                        ));
                    }
                    if case.deepest_contact >= PENETRATION_TOLERANCE {
                        failures.push(format!(
                            "{} at {:.0} mm, {:.0}°, activation {}: {:.2} mm inside bone",
                            muscles[*m],
                            spacings[*s] * 1e3,
                            case.angle,
                            case.activation,
                            case.deepest_contact * 1e3
                        ));
                    }
                }
            }
            Err(error) => failures.push(format!(
                "{} at {:.0} mm: {error}",
                muscles[*m],
                spacings[*s] * 1e3
            )),
        }
    }
    // The force claim (within 5 % of the line muscle) is not asserted: it
    // is not met, and the table above is the record of by how much.
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

/// Each muscle alone, relaxed, at four elbow angles: its passive elbow
/// moment beside its line muscle's. Run with
/// `cargo test -p biomech_arm --test tissue_muscles -- --ignored --nocapture passive`
/// (about five minutes).
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_the_passive_elbow_moment_of_every_muscle() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    let names: Vec<&str> = tissue
        .muscles
        .iter()
        .filter(|muscle| matches!(muscle.insertion.on, AttachedTo::Bone { .. }))
        .map(|muscle| muscle.name.as_str())
        .collect();
    let angles = [11.9, 20.0, 50.0, 90.0];
    let mut outcomes = Vec::new();
    std::thread::scope(|scope| {
        let running: Vec<_> = names
            .iter()
            .map(|name| {
                let tissue = &tissue;
                scope.spawn(move || {
                    measure(tissue, name, 0.008, &angles, &[RESTING], |_, _, _, _| {})
                        .map(|(_, cases)| cases)
                        .map_err(|error| error.to_string())
                })
            })
            .collect();
        for handle in running {
            outcomes.push(
                handle
                    .join()
                    .unwrap_or_else(|_| Err("the measurement panicked".into())),
            );
        }
    });
    println!("| muscle | elbow | body pull | line pull | body moment | line moment |");
    println!("|---|---|---|---|---|---|");
    let mut totals = vec![(0.0, 0.0); angles.len()];
    for (name, outcome) in names.iter().zip(&outcomes) {
        match outcome {
            Ok(cases) => {
                for (slot, case) in cases.iter().enumerate() {
                    println!(
                        "| {name} | {:.1}° | {:.1} N | {:.1} N | {:+.3} N·m | {:+.3} N·m |",
                        case.angle,
                        case.body_force,
                        case.line_force,
                        case.body_moment,
                        case.line_moment
                    );
                    totals[slot].0 += case.body_moment;
                    totals[slot].1 += case.line_moment;
                }
            }
            Err(error) => println!("| {name} | failed: {error} |"),
        }
    }
    for (angle, (body, line)) in angles.iter().zip(&totals) {
        println!("| all | {angle:.1}° | | | {body:+.3} N·m | {line:+.3} N·m |");
    }
    Ok(())
}

/// Where a body's force and moment go, beside its line muscle: the evidence
/// for and against the diagnoses of the force and moment gaps. Each muscle
/// alone on 8 mm cubes, relaxed and fully active, at six elbow angles. For
/// every state: the pull and its capacity station by station along the belly
/// (reference cross-section times the fibre stress at the station's mean
/// stretch), the elbow moment split into what the attachments and what the
/// contact with bone deliver, and the moment arm of each. Run with
/// `cargo test -p biomech_arm --features parallel --test tissue_muscles -- --ignored --nocapture where`
/// (`TISSUE_MUSCLES` chooses the muscles; all nine by default).
#[test]
#[ignore = "a measurement that takes a quarter of an hour"]
fn measure_where_each_body_loses_force_and_moment() -> TestResult {
    use biomech::tissue::material::FibreLaw;
    let tissue = TissueDefinition::atlas()?;
    // The short head of biceps ends on the long head and cannot be measured
    // alone.
    let all: Vec<String> = tissue
        .muscles
        .iter()
        .filter(|m| matches!(m.insertion.on, AttachedTo::Bone { .. }))
        .map(|m| m.name.clone())
        .collect();
    let chosen = std::env::var("TISSUE_MUSCLES").unwrap_or_else(|_| all.join(","));
    let muscles: Vec<&str> = chosen.split(',').map(str::trim).collect();
    // `TISSUE_ANGLES` (degrees, separated by commas) measures at other angles.
    let angles: Vec<f64> = std::env::var("TISSUE_ANGLES")
        .ok()
        .and_then(|text| text.split(',').map(|a| a.trim().parse().ok()).collect())
        .unwrap_or_else(|| vec![11.9, 30.0, 50.0, 70.0, 90.0, 110.0]);
    let mut reports: Vec<Result<String, String>> = Vec::new();
    std::thread::scope(|scope| {
        let running: Vec<_> = muscles
            .iter()
            .map(|name| {
                let (tissue, angles) = (&tissue, &angles);
                scope.spawn(move || -> Result<String, String> {
                    use std::fmt::Write as _;
                    let mut text = String::new();
                    let inspect = |arm: &Arm, bodies: &TissueArm, case: &Case, load: &TissueLoad| {
                        let info = &bodies.bodies[0];
                        // The belly law of a station: that of any of its muscle cubes.
                        let law_of = |station: usize| {
                            info.fibres
                                .iter()
                                .zip(&info.station_of_cube)
                                .find_map(|(law, &at)| (at == station).then_some(*law).flatten())
                        };
                        let belly = bodies.belly(0).unwrap_or_default();
                        // Per station: its place, the force it carries at its mean stretch,
                        // the most it can carry fully active (over stretches that put the
                        // fibres between 0.6 and 1.2 of optimal length), and the normalised
                        // fibre length.
                        let carried: Vec<(f64, f64, f64, f64)> = belly
                            .iter()
                            .filter_map(|station| {
                                let law = law_of(station.station)?;
                                let area = info.stations.area[station.station];
                                let capacity = (0..=60)
                                    .map(|step| {
                                        let stretch = 1.0
                                            + (0.6 + 0.01 * f64::from(step)
                                                - law.norm_length(1.0))
                                                / law.length_gain();
                                        area * law.response(stretch, 1.0).stress
                                    })
                                    .fold(0.0, f64::max);
                                Some((
                                    station.place,
                                    area * law.response(station.stretch, case.activation).stress,
                                    capacity,
                                    law.norm_length(station.stretch),
                                ))
                            })
                            .collect();
                        let weakest = carried
                            .iter()
                            .min_by(|a, b| a.2.total_cmp(&b.2))
                            .copied()
                            .unwrap_or_default();
                        let lowest_carried =
                            carried.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
                        let highest_carried = carried.iter().map(|c| c.1).fold(0.0, f64::max);
                        let (short, long) = (
                            carried.iter().map(|c| c.3).fold(f64::INFINITY, f64::min),
                            carried.iter().map(|c| c.3).fold(0.0, f64::max),
                        );
                        let contact = load.contact_joint_forces[0];
                        let attached = load.joint_forces[0] - contact;
                        // Where the body lies: the least distance from the elbow's axis of
                        // the centroid of any belly station's surface, and of the line
                        // muscle's path.
                        let skeleton = arm.model.skeleton();
                        let q = elbow(case.angle);
                        let axis_distance = || -> Option<(f64, f64)> {
                            let kinematics = skeleton.kinematics(&q).ok()?;
                            let link = (0..skeleton.link_count())
                                .find(|&link| skeleton.coordinate_of(link) == Some(0))?;
                            let axis = skeleton.joint_axis(&kinematics, link).ok()??;
                            let on_axis = *kinematics.origin(link).ok()?;
                            let distance = |point: &nalgebra::Vector3<f64>| {
                                let offset = point - on_axis;
                                (offset - axis * offset.dot(&axis)).norm()
                            };
                            let positions = bodies.tissue.surface_positions(0);
                            let (first, last) = info.belly_stations?;
                            let mut nearest = f64::INFINITY;
                            for station in first..=last {
                                let points: Vec<_> = positions
                                    .iter()
                                    .zip(&info.station_of_point)
                                    .filter(|(_, &at)| at == station)
                                    .map(|(p, _)| *p)
                                    .collect();
                                if !points.is_empty() {
                                    let centroid = points
                                        .iter()
                                        .sum::<nalgebra::Vector3<f64>>()
                                        / points.len() as f64;
                                    nearest = nearest.min(distance(&centroid));
                                }
                            }
                            let path = arm.model.muscles()[info.line.index]
                                .path
                                .state(skeleton, &q)
                                .ok()?;
                            let line_nearest =
                                path.points.iter().map(distance).fold(f64::INFINITY, f64::min);
                            Some((nearest, line_nearest))
                        };
                        let (belly_near, line_near) = axis_distance().unwrap_or((f64::NAN, f64::NAN));
                        let _ = writeln!(
                            text,
                            "| {name} | {:.0}° | {:.2} | {:.1} N | {:.1} N | {:.3} | {:.1} N at {:.0} % | \
                             {:.1}–{:.1} N | {:.2}–{:.2} | {:.1} mm | {:+.2} N·m | {:+.2} N·m | {:+.2} N·m | \
                             {:.1} mm | {:.1} mm | {:.1} mm | {:.1} mm | {:.1} mm |",
                            case.angle,
                            case.activation,
                            case.body_force,
                            case.line_force,
                            case.body_force / case.line_force,
                            weakest.2,
                            weakest.0 * 100.0,
                            lowest_carried,
                            highest_carried,
                            short,
                            long,
                            bodies.belly_length(0).unwrap_or(f64::NAN) * 1e3,
                            attached,
                            contact,
                            case.line_moment,
                            1e3 * attached / case.body_force,
                            1e3 * load.joint_forces[0] / case.body_force,
                            1e3 * case.line_moment / case.line_force,
                            1e3 * belly_near,
                            1e3 * line_near,
                        );
                    };
                    let (bodies, cases) =
                        measure(tissue, name, 0.008, angles, &[RESTING, 1.0], inspect)
                            .map_err(|error| format!("{name}: {error}"))?;
                    let info = &bodies.bodies[0];
                    let _ = writeln!(
                        text,
                        "| {name} | belly {:.1} mm, line fibre span {:.1} mm, optimal fibre length \
                         {:.1} mm, reference stretch r {:.3}; muscle volume {:.1} cm³ of {:.1} cm³; \
                         belly area mean {:.2}, smallest {:.2}, largest {:.2} cm²; line volume ÷ \
                         optimal length {:.2} cm²; fibre angle {:.1}°; κ {:.3}; tendon strain at \
                         peak force {:.4} |",
                        info.facts.belly * 1e3,
                        info.line.fibre_span * 1e3,
                        info.line.parameters.optimal_fiber_length * 1e3,
                        info.line.norm_fibre_length,
                        info.facts.muscle_volume * 1e6,
                        tissue.muscle(name).map_or(0.0, |m| m.volume) * 1e6,
                        info.facts.mean_belly_area * 1e4,
                        info.facts.smallest_belly_area * 1e4,
                        info.facts.largest_area * 1e4,
                        tissue.muscle(name).map_or(0.0, |m| m.volume)
                            / info.line.parameters.optimal_fiber_length
                            * 1e4,
                        info.facts.mean_fibre_angle.to_degrees(),
                        info.facts.length_gain,
                        info.facts.tendon_strain,
                    );
                    // Excursion: relaxed normalised fibre length against the angle, line and
                    // body (the body's from its belly's mean stretch).
                    let relaxed: Vec<&Case> =
                        cases.iter().filter(|c| c.activation < 0.5).collect();
                    for pair in relaxed.windows(2) {
                        let (a, b) = (pair[0], pair[1]);
                        let _ = writeln!(
                            text,
                            "| {name} | {:.0}°→{:.0}° | line Δl̃ per 10° {:+.4} |",
                            a.angle,
                            b.angle,
                            10.0 * (b.line_norm_length - a.line_norm_length) / (b.angle - a.angle)
                        );
                    }
                    Ok(text)
                })
            })
            .collect();
        for handle in running {
            reports.push(
                handle
                    .join()
                    .unwrap_or_else(|_| Err("the measurement panicked".into())),
            );
        }
    });
    println!(
        "| muscle | elbow | activation | body pull | line pull | body ÷ line | weakest station's \
         capacity, where | force the stations carry (lowest–highest) | normalised fibre length \
         (shortest–longest station) | belly length | moment: attachments | moment: contact with \
         bone | line moment | moment arm: attachments | moment arm: all | line moment arm | \
         nearest belly station to the elbow axis | nearest point of the line path |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    let mut failures = Vec::new();
    for report in reports {
        match report {
            Ok(text) => print!("{text}"),
            Err(error) => failures.push(error),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}
