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
mod pictures;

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
use biomech_arm::tissue_definition::{
    AttachedTo, StagedBodies, TissueDefinition, ATLAS_FOREARM_JSON,
};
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
    // The committed arm, or the variant `KENOMA_VARIANT` names.
    let definition: ArmDefinition = common::variant::arm_definition()?;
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

/// The body settings of the measurements on cubes of edge `spacing`:
/// `TISSUE_OUTER=tied` ties the outer nodes of the cut cubes, `free` leaves
/// them free; unset, as [`BodySettings::with_spacing`] has it.
fn body_settings(spacing: f64) -> BodySettings {
    let mut settings = BodySettings::with_spacing(spacing);
    match std::env::var("TISSUE_OUTER").as_deref() {
        Ok("tied") => settings.tie_outer_nodes = true,
        Ok("free") => settings.tie_outer_nodes = false,
        _ => {}
    }
    // `TISSUE_GAIN=belly` gives every muscle cube the belly's gain, as
    // before the fibre path's own was used; `path` the default.
    match std::env::var("TISSUE_GAIN").as_deref() {
        Ok("belly") => settings.path_gain = false,
        Ok("path") => settings.path_gain = true,
        _ => {}
    }
    // `TISSUE_STRENGTH=bundle` gives each cube the strength of the bundle of
    // fibres through it; `station` its station's, the default.
    match std::env::var("TISSUE_STRENGTH").as_deref() {
        Ok("bundle") => settings.bundle_strength = true,
        Ok("station") => settings.bundle_strength = false,
        // and `inflow` also lets the fibres join an even inflow over a
        // fleshy origin.
        Ok("inflow") => (settings.bundle_strength, settings.origin_inflow) = (true, true),
        _ => {}
    }
    // `TISSUE_JOIN=1` joins the internal tendon's cubes that meet along an
    // edge only.
    if std::env::var("TISSUE_JOIN").as_deref() == Ok("1") {
        settings.joined_tendon = true;
    }
    // `TISSUE_STRAIGHT=1` builds the fibres onto an internal tendon straight.
    if std::env::var("TISSUE_STRAIGHT").as_deref() == Ok("1") {
        settings.straight_fibres = true;
    }
    // `TISSUE_FIBRES=line` builds every body's fibres from origin to
    // insertion, as before the internal tendons (tissue round 10); `own`
    // gives the fibres onto an internal tendon their own path's length as
    // their resting length.
    match std::env::var("TISSUE_FIBRES").as_deref() {
        Ok("line") => settings.internal_tendons = false,
        Ok("own") => settings.own_fibre_lengths = true,
        _ => {}
    }
    // `TISSUE_OWN_CUBES=no` builds a body whose definition gives it cubes
    // of its own on the measurement's cubes instead (lane T, stage F0: the
    // convergence of a thin body).
    if std::env::var("TISSUE_OWN_CUBES").as_deref() == Ok("no") {
        settings.own_cube_edges = false;
    }
    settings.bind_by_area = common::bind_by_area(settings.bind_by_area);
    (settings.bind_reach, settings.bind_reach_everywhere) = common::bind_reach(settings.bind_reach);
    // Tissue round T29: `TISSUE_ORIGIN_REACH=on|off`.
    settings.bind_reach_origins = match common::bind_reach_origins(settings.bind_reach_origins) {
        Ok(on) => on,
        Err(error) => panic!("{error}"),
    };
    // Tissue round T30: `TISSUE_INSERTION=anchor|nodes`,
    // `TISSUE_ANCHOR_STIFFNESS`.
    settings.anchored_insertions = match common::anchored_insertions(settings.anchored_insertions)
    {
        Ok(list) => list,
        Err(error) => panic!("{error}"),
    };
    settings.anchor_stiffness = match common::anchor_stiffness(settings.anchor_stiffness) {
        Ok(stiffness) => stiffness,
        Err(error) => panic!("{error}"),
    };
    // Lane S1: `TISSUE_VOLUME=aggregate|cube`.
    settings.aggregate_volume = match common::aggregate_volume(settings.aggregate_volume) {
        Ok(on) => on,
        Err(error) => panic!("{error}"),
    };
    // Tissue round T26: `TISSUE_TENDON_FORCE=whole|inserted`.
    settings.internal_tendon_force =
        match common::internal_tendon_force(settings.internal_tendon_force) {
            Ok(force) => force,
            Err(error) => panic!("{error}"),
        };
    // Tissue round T27: `TISSUE_TENDON_LAW=force|measured|measured-internal`.
    settings.tendon_law = match common::tendon_law(settings.tendon_law) {
        Ok(law) => law,
        Err(error) => panic!("{error}"),
    };
    // Lane F1: `TISSUE_FILL=exact|sampled`.
    settings.fill = match common::fill(settings.fill) {
        Ok(fill) => fill,
        Err(error) => panic!("{error}"),
    };
    settings
}

/// Pull of body `index` on the bone of its insertion, in newtons.
fn insertion_pull(bodies: &TissueArm, index: usize, load: &TissueLoad) -> f64 {
    // Lane T, stage F0: a body whose tendon runs on as a line pulls its
    // insertion through it.
    if !load.bodies[index].tendons.is_empty() {
        return load.bodies[index]
            .tendons
            .iter()
            .map(|tendon| tendon.tension)
            .sum();
    }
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
    let started = Instant::now();
    let outcome = bodies
        .tissue
        .step(skeleton, &elbow(to.0), &[vec![to.1]], time_step);
    if std::env::var("TISSUE_TRACE").is_ok() {
        // One line per solve: where it went, and how it ended.
        let how = match &outcome {
            Ok(load) => format!(
                "balanced in {} iterations ({} with the positive stiffness; {} halvings of the \
                 bound nodes' move), residual {:.1e} N",
                load.bodies[0].solve.iterations,
                load.bodies[0].solve.positive_steps,
                load.bodies[0].halvings,
                load.bodies[0].solve.residual
            ),
            Err(error) => error.to_string(),
        };
        println!(
            "TRACE {} {:.0} mm | {:.2}° a{:.3} → {:.2}° a{:.3} in {:.4} s | {how} | {:.1} s |",
            bodies.bodies[0].name,
            bodies.settings.spacing * 1e3,
            from.0,
            from.1,
            to.0,
            to.1,
            time_step,
            started.elapsed().as_secs_f64()
        );
    }
    if let (Err(CoupledError::NotConverged { at, .. }), true) =
        (&outcome, std::env::var("TISSUE_TRACE").is_ok())
    {
        println!("TRACE {}", where_stuck(bodies, at));
    }
    match outcome {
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

/// What kind of node of the single body of `bodies` lies nearest the point
/// `at` (world, metres) where a search stopped: bound, tied, an outer node
/// left free, or a node of a whole cube; with the filled fractions and
/// regions of the cubes it is a corner of, and how many of their corners
/// are bound.
fn where_stuck(bodies: &TissueArm, at: &[f64; 3]) -> String {
    let point = nalgebra::Vector3::new(at[0], at[1], at[2]);
    let Some(body) = bodies.tissue.body(0) else {
        return "no body".into();
    };
    let Some(touch) = body.touch.as_ref() else {
        return "no lattice".into();
    };
    let x = bodies.tissue.positions(0);
    let Some((node, distance)) = x
        .iter()
        .enumerate()
        .map(|(node, p)| (node, (p - point).norm()))
        .min_by(|a, b| a.1.total_cmp(&b.1))
    else {
        return "no nodes".into();
    };
    let bound: Vec<usize> = body.attachments.iter().map(|a| a.node).collect();
    let tied = body
        .solid
        .extension()
        .is_some_and(|extension| extension.is_tied(node));
    let mut cubes = Vec::new();
    let mut whole = false;
    for (index, cell) in touch.lattice.cells().iter().enumerate() {
        if cell.nodes.contains(&node) {
            whole |= cell.fill >= 1.0 - 1e-9;
            let corners_bound = cell.nodes.iter().filter(|n| bound.contains(n)).count();
            cubes.push(format!(
                "fill {:.2} {:?} {} bound",
                cell.fill, bodies.bodies[0].regions[index], corners_bound
            ));
        }
    }
    let kind = if bound.contains(&node) {
        "bound"
    } else if tied {
        "tied"
    } else if whole {
        "of a whole cube"
    } else {
        "outer, left free"
    };
    format!(
        "stuck nearest node {node} ({kind}, {:.1} mm away); its cubes: {}",
        distance * 1e3,
        cubes.join("; ")
    )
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
    inspect: impl FnMut(&Arm, &TissueArm, &Case, &TissueLoad),
) -> Result<(TissueArm, Vec<Case>), Box<dyn Error>> {
    measure_at_pace(
        tissue,
        name,
        spacing,
        angles,
        activations,
        Pace::default(),
        inspect,
    )
}

/// How fast [`measure`] carries a body from state to state.
#[derive(Clone, Copy, Debug)]
struct Pace {
    /// Largest turn of the elbow in one time step, in degrees.
    turn: f64,
    /// Largest change of activation in one time step.
    activation: f64,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            turn: 1.0,
            activation: ACTIVATION_STEP,
        }
    }
}

/// As [`measure`], at a chosen pace.
fn measure_at_pace(
    tissue: &TissueDefinition,
    name: &str,
    spacing: f64,
    angles: &[f64],
    activations: &[f64],
    pace: Pace,
    mut inspect: impl FnMut(&Arm, &TissueArm, &Case, &TissueLoad),
) -> Result<(TissueArm, Vec<Case>), Box<dyn Error>> {
    let arm = elbow_arm(tissue, &[name])?;
    let skeleton = arm.model.skeleton();
    let mut bodies = TissueArm::build(
        &arm,
        tissue,
        &[name],
        // `TISSUE_BONES=0` leaves the bones out, to see what contact does.
        &if std::env::var("TISSUE_BONES").as_deref() == Ok("0") {
            Contact::none()
        } else {
            Contact::all()
        },
        &body_settings(spacing),
        &SolveSettings {
            // `TISSUE_ITERATIONS` allows each search more iterations.
            max_iterations: std::env::var("TISSUE_ITERATIONS")
                .ok()
                .and_then(|text| text.parse().ok())
                .unwrap_or(SolveSettings::default().max_iterations),
            // `TISSUE_PRESSURE` (pascals) sizes the contact penalty for
            // another pressure.
            contact_pressure: std::env::var("TISSUE_PRESSURE")
                .ok()
                .and_then(|text| text.parse().ok())
                .unwrap_or(SolveSettings::default().contact_pressure),
            // `TISSUE_UPDATES` allows another number of updates of the
            // contact pressures (0: the plain penalty).
            max_contact_updates: std::env::var("TISSUE_UPDATES")
                .ok()
                .and_then(|text| text.parse().ok())
                .unwrap_or(SolveSettings::default().max_contact_updates),
            ..SolveSettings::default()
        },
    )?;
    let line = bodies.bodies[0].line;
    let path = &arm.model.muscles()[line.index].path;
    let mut angle = arm.reference_pose()[0].to_degrees();
    let mut activation = RESTING;
    // The first balance from the shape as built, free of overlap (I46).
    let (start_overlap, _, _) = bodies.start(skeleton, &elbow(angle), &[activation])?;
    println!(
        "{name} at {:.0} mm: {} nodes; overlap with bone at the start {:.2} mm (outside the \
         attachment zones)",
        spacing * 1e3,
        bodies.bodies[0].facts.nodes,
        start_overlap * 1e3
    );
    let mut cases = Vec::new();
    for &target in angles {
        // Turn the elbow a degree (or the pace's turn) at a time.
        let turns = (((target - angle).abs() / pace.turn).ceil() as usize).max(1);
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
            let ramps = (((wanted - from).abs() / pace.activation).ceil() as u32).max(1);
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
        let ramps = (((RESTING - from).abs() / pace.activation).ceil() as u32).max(1);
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
    // The elbow's nine bodies of `tissue.json` and, since tissue round 24,
    // extensor carpi radialis brevis from `tissue-forearm.json`, on by
    // default (a model count), with its interface law with ECRL.
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names.len(), 10, "{names:?}");
    assert_eq!(names[9], "extensor_carpi_radialis_brevis");
    assert_eq!(tissue.interfaces.len(), 1);
    // Asking again for a body on by default changes nothing.
    let forearm = StagedBodies::from_json(ATLAS_FOREARM_JSON)?;
    assert_eq!(forearm.on_by_default, ["extensor_carpi_radialis_brevis"]);
    assert_eq!(
        tissue.with_staged(&forearm, &["extensor_carpi_radialis_brevis"])?,
        tissue
    );
    for muscle in &tissue.muscles {
        let line = definition
            .muscles
            .iter()
            .find(|line| line.name == muscle.name)
            .ok_or_else(|| format!("the arm has no muscle `{}`", muscle.name))?;
        // The stored volume is the one the surface encloses; for a forearm
        // body cut at its musculotendinous junction (stage F0) it is the
        // whole muscle's, which sets its peak force, and the surface
        // encloses the belly short of the junction.
        let enclosed = muscle.surface.mesh()?.signed_volume();
        if muscle.tendon_line.is_some() {
            assert!(
                enclosed < muscle.volume && enclosed > 0.9 * muscle.volume,
                "{}: {enclosed} of {}",
                muscle.name,
                muscle.volume
            );
        } else {
            assert!(
                (enclosed / muscle.volume - 1.0).abs() < 1e-6,
                "{}",
                muscle.name
            );
        }
        // Peak force of the line muscle from that volume: the specific
        // tension times the physiological cross-section. The tissue's
        // specific tension is the line muscles' (spec.toml specific_tension,
        // 58.7 N/cm² since the cleanup pass of 2026-11-19; 50.8 before).
        let force = line_peak_force(&tissue, muscle, line.optimal_fibre_length);
        assert!(
            (force - 587_000.0 * muscle.volume / line.optimal_fibre_length).abs() < 1e-6 * force,
            "{}",
            muscle.name
        );
        // The arm definition's own peak force follows the same rule: the
        // atlas volume times the volume factor of a muscle the line model
        // takes at its measured size (tissue round 14), which the tissue
        // body's surface is scaled to as well since the owner's ruling of
        // 2026-11-19, so the two agree with no further factor.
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
    // Together the nine surfaces enclose 686.7 cm³ (re-pinned in the
    // cleanup pass of 2026-11-19, a model value: the bodies at the line
    // muscles' measured sizes, biceps 125.8, brachialis 128.1,
    // brachioradialis 56.2, pronator teres 24.0, triceps 327.3 and the long
    // radial wrist extensor 25.3; at the atlas sizes, variant `sizes-atlas`,
    // they were 690 cm³). Re-pinned in tissue round 19 (a model value): the
    // forearm share rule gives the long radial wrist extensor its measured
    // share, 32.9 cm³, and the nine enclose 694.3 cm³. Tissue round 24 (a
    // model value): with extensor carpi radialis brevis on by default, its
    // whole muscle's 19.0 cm³ (the belly's surface 18.35) makes 713.3 cm³.
    let total: f64 = tissue.muscles.iter().map(|muscle| muscle.volume).sum();
    assert!((total * 1e6 - 713.3).abs() < 1.0, "{} cm³", total * 1e6);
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
    // All nine elbow muscles on 8 mm cubes (and, since tissue round 24,
    // extensor carpi radialis brevis on its own 3 mm), with the bones and each other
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
    // The elbow's nine and, since tissue round 24, ECRB (a model count).
    assert_eq!(first.bodies.len(), 10);
    assert_eq!(first.obstacles, ["humerus", "ulna", "radius"]);
    assert_eq!(first.pairs, second.pairs);
    let (mut nodes, mut tied) = (0, 0);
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
        // A forearm body (ECRB, on by default since tissue round 24) is held
        // at its origin by a tendon of origin, not by bound nodes, and its
        // insertion is the cap its tendon line pulls.
        let defined = tissue.muscle(&body.name).ok_or("no definition")?;
        assert!(
            body.facts.origin_nodes > 0 || defined.origin_tendon.is_some(),
            "{}",
            body.name
        );
        // Lane T30: an anchored insertion (biceps' long head by default) is
        // held by its footprint's anchor points, not by bound nodes.
        assert_eq!(
            body.facts.insertion_nodes == 0,
            body.name == "biceps_short"
                || defined.tendon_line.is_some()
                || settings.anchored_insertions.contains(&body.name.as_str()),
            "{}",
            body.name
        );
        assert!(
            first.pairs.iter().any(|&(a, b)| a == index || b == index),
            "{} touches no other muscle",
            body.name
        );
        assert!(body.facts.belly > 0.03, "{}", body.name);
        // The outer nodes of its cut cubes follow its whole cubes
        // (`biomech::tissue::extension`); the bound nodes are never tied.
        let built = first.tissue.body(index).ok_or("no body")?;
        let extension = built.solid.extension().ok_or("no tied nodes")?;
        assert_eq!(extension.tied().len(), body.facts.tied_nodes);
        for attachment in &built.attachments {
            assert!(!extension.is_tied(attachment.node), "{}", body.name);
        }
        tied += body.facts.tied_nodes;
        nodes += body.facts.nodes;
        // The fibre paths through the belly are finite and positive, and
        // none is longer than the body itself is long along its fibres.
        let [short, middle, long] = body.facts.path_lengths;
        println!(
            "{}: belly {:.1} mm along its stations; fibre paths through it {:.1}, {:.1}, {:.1} mm \
             (10th, 50th, 90th percentile by volume)",
            body.name,
            body.facts.belly * 1e3,
            short * 1e3,
            middle * 1e3,
            long * 1e3
        );
        assert!(
            short > 0.0 && short <= middle && middle <= long,
            "{}",
            body.name
        );
        assert!(long < 1.5 * body.facts.length, "{}", body.name);
    }
    // On cubes this coarse the thin pronator teres has no whole cube, and
    // nothing of it is tied; the other bodies have hundreds of tied nodes.
    assert!(tied > nodes / 5, "{tied} of {nodes} nodes tied");
    // The short head joins the long head: one group holds every body.
    assert_eq!(first.tissue.group_count(), 1);
    println!(
        "{} bodies, {nodes} nodes, {} pairs in contact, built in {seconds:.1} s",
        first.bodies.len(),
        first.pairs.len()
    );
    Ok(())
}

#[test]
fn a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone() -> TestResult {
    // The long head of triceps on 5 mm cubes, in the atlas pose and with
    // the elbow at 60°, relaxed and half active. A short version of the
    // measurement below, which gives the whole table at several spacings.
    //
    // Why 5 mm, not the curl's 8 mm (tissue round 18): the test compares the
    // body with its own line muscle, so the body must be resolved finely
    // enough that its answer no longer depends on the cubes. Half active,
    // the body pulls (`measure_single_muscles_beside_their_line_muscles`,
    // `TISSUE_MUSCLES=triceps_long TISSUE_SPACINGS=0.008,0.007,0.006,0.005,0.004`):
    //
    // | cubes | 8 mm  | 7 mm  | 6 mm  | 5 mm  | 4 mm  |
    // |-------|-------|-------|-------|-------|-------|
    // | 11.9° | 0.850 | 0.885 | 0.877 | 0.873 | 0.885 |
    // | 60°   | 0.924 | 0.958 | 0.951 | 0.944 | 0.945 |
    //
    // From 7 mm down the ratio stays within 0.873–0.885 and 0.944–0.958; on
    // 8 mm cubes it is 0.028 and 0.023 below the mean of 6, 5 and 4 mm
    // (0.878, 0.947): that is the 8 mm lattice's discretisation error, and
    // the 0.8497 the test gave on 8 mm cubes was that error, not the body's.
    // The limits are unchanged; only the resolution is the converged one.
    // The committed tissue, or the variant's (`KENOMA_VARIANT`, tissue
    // round 20's diagnosis of the merge with joint round 16).
    let tissue = common::variant::tissue()?;
    let (bodies, cases) = measure(
        &tissue,
        "triceps_long",
        0.005,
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
    // The body is still a little weaker than the line muscle, though each
    // station of its belly is as strong as the line muscle
    // (`biomech::tissue::belly`): half active it pulls 0.88 of the line
    // muscle's pull in the atlas pose and 0.93 at 60° (0.95 before it was
    // bound only beyond the olecranon's capsule, `models/arm/tissue-spec.toml`,
    // and before each cube took its own fibre path's gain). It pulled 0.63
    // and 0.72 with each cut cube's energy spread over the cube and its outer
    // nodes free, and 0.68 and 0.78 with the energy over the tissue alone,
    // before the outer nodes were tied to the whole cubes beside them
    // (`biomech::tissue::extension`). Between 0.85 and 1; the measurements
    // below give the whole table.
    print_cases("triceps_long", 0.005, &cases);
    for case in [&cases[1], &cases[3]] {
        let ratio = case.body_force / case.line_force;
        assert!(ratio > 0.85 && ratio < 1.0, "body over line {ratio}");
    }
    println!(
        "κ {:.3}, tendon strain at peak force {:.4}",
        bodies.bodies[0].facts.length_gain, bodies.bodies[0].facts.tendon_strain
    );
    Ok(())
}

/// Tissue round 22: the count of a body's muscle beyond the passive curve's
/// measured range (`passive_range::body_beyond_measured`) covers the
/// muscle's volume, splits it at the limit, and in the reference shape
/// (every fibre at the line muscle's reference length) gives the line
/// muscle's passive tension.
#[test]
fn a_bodys_muscle_beyond_the_measured_passive_range_is_counted() -> TestResult {
    use biomech_arm::passive_range::body_beyond_measured;
    let tissue = TissueDefinition::atlas()?;
    let names = ["triceps_lateral"];
    let arm = elbow_arm(&tissue, &names)?;
    let bodies = TissueArm::build(
        &arm,
        &tissue,
        &names,
        &Contact::none(),
        &BodySettings::with_spacing(0.008),
        &SolveSettings::default(),
    )?;
    let info = &bodies.bodies[0];
    let all = body_beyond_measured(&bodies, 0, 0.0, 0.0)?;
    let none = body_beyond_measured(&bodies, 0, 0.0, f64::INFINITY)?;
    let limit = biomech_arm::passive_range::measured_to(&arm).ok_or("no measured range")?;
    let found = body_beyond_measured(&bodies, 0, 0.0, limit)?;
    println!(
        "{found:?}; muscle cubes' volume {:.2} cm³",
        info.facts.muscle_volume * 1e6
    );
    assert_eq!(all.volume_beyond, all.muscle_volume);
    assert_eq!(all.passive_force_beyond, all.passive_force);
    assert_eq!(none.volume_beyond, 0.0);
    assert!(none.flag("anywhere", f64::INFINITY).is_none());
    assert!(found.volume_beyond <= found.muscle_volume);
    assert!(found.passive_force_beyond <= found.passive_force);
    assert!(
        (found.muscle_volume / info.facts.muscle_volume - 1.0).abs() < 0.05,
        "{} against {}",
        found.muscle_volume,
        info.facts.muscle_volume
    );
    // Unstretched, every Gauss point is at the reference length.
    assert!((found.longest - info.line.norm_fibre_length).abs() < 1e-6);
    Ok(())
}

/// Tissue round 22: where one body's surface lies inside another's as
/// built (`TISSUE_PAIR=a,b`, default the long head of triceps in the
/// lateral), and how the cubes that carry those points are held: for each
/// of the deepest points of `a` inside `b` (outside `a`'s attachment
/// zones), how many of the eight corners of `a`'s cube that carries it,
/// and of `b`'s cube that holds it, are bound to a bone, and how far the
/// point is from each body's nearest end vertex. A point whose cubes are
/// bound in both bodies cannot be moved out by contact. Run with
/// `cargo test -p biomech_arm --test tissue_muscles -- --ignored --nocapture where_one_body`.
/// Tissue round T27: with the measured tendon law every tendon cube,
/// internal or not, takes the tissue's own law with the definition's
/// modulus, whatever its station carries; with `measured-internal` only the
/// internal tendon's; with the law by force (the default) none. Brachialis,
/// on 8 mm cubes.
#[test]
fn the_measured_tendon_law_gives_every_tendon_cube_the_tissues_own_stiffness() -> TestResult {
    use biomech::tissue::material::DeviceFibreLaw;
    use biomech::tissue::regions::Region;
    use biomech_arm::tissue_arm::{MuscleBody, TendonTissueLaw};
    let tissue = TissueDefinition::atlas()?;
    let arm = elbow_arm(&tissue, &["brachialis"])?;
    let muscle = tissue
        .muscles
        .iter()
        .find(|m| m.name == "brachialis")
        .ok_or("no brachialis")?;
    let modulus = tissue.constants.tendon_modulus.as_ref().ok_or("no modulus")?.value;
    for (law, internal, external) in [
        (TendonTissueLaw::Force, false, false),
        (TendonTissueLaw::Measured, true, true),
        (TendonTissueLaw::MeasuredInternal, true, false),
    ] {
        let settings = BodySettings {
            tendon_law: law,
            ..BodySettings::with_spacing(0.008)
        };
        let body = MuscleBody::build(&arm, &tissue, muscle, &settings)?;
        let mut seen = [0usize; 2];
        for (cube, region) in body.regions.cells.iter().enumerate() {
            let wanted = match region {
                Region::Muscle => continue,
                Region::InternalTendon => internal,
                _ => external,
            };
            seen[usize::from(*region == Region::InternalTendon)] += 1;
            match body.device_law_of(cube) {
                Some(DeviceFibreLaw::ToeLinearTendon([e, ..])) => {
                    assert!(wanted, "{law:?}: cube {cube} ({region:?}) has the measured law");
                    assert_eq!(e, modulus);
                }
                Some(DeviceFibreLaw::Tendon(_)) => {
                    assert!(!wanted, "{law:?}: cube {cube} ({region:?}) has the law by force");
                }
                other => panic!("{law:?}: cube {cube} ({region:?}) has {other:?}"),
            }
        }
        assert!(seen[0] > 0 && seen[1] > 0, "{law:?}: tendon cubes {seen:?}");
    }
    Ok(())
}

#[test]
#[ignore = "a measurement that takes a minute"]
fn measure_where_one_body_lies_inside_another_as_built() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    let pair = std::env::var("TISSUE_PAIR").unwrap_or("triceps_long,triceps_lateral".into());
    let names: Vec<&str> = pair.split(',').map(str::trim).collect();
    let [first, second] = names[..] else {
        return Err("TISSUE_PAIR names two bodies".into());
    };
    let arm = elbow_arm(&tissue, &names)?;
    let spacing = numbers_from_env("TISSUE_SPACING", &[0.008])[0];
    let bodies = TissueArm::build(
        &arm,
        &tissue,
        &names,
        &Contact::all(),
        &BodySettings::with_spacing(spacing),
        &SolveSettings::default(),
    )?;
    let (a, b) = (
        bodies.body(first).ok_or("no first body")?,
        bodies.body(second).ok_or("no second body")?,
    );
    let ends = |name: &str| -> Result<Vec<nalgebra::Vector3<f64>>, Box<dyn Error>> {
        let muscle = tissue.muscle(name).ok_or("no muscle")?;
        let mesh = muscle.surface.mesh()?;
        Ok(muscle
            .origin
            .vertices
            .iter()
            .chain(&muscle.insertion.vertices)
            .chain(muscle.held.iter().flat_map(|h| h.vertices.iter()))
            .map(|&v| mesh.vertices()[v as usize])
            .collect())
    };
    let (ends_a, ends_b) = (ends(first)?, ends(second)?);
    let nearest = |list: &[nalgebra::Vector3<f64>], p: &nalgebra::Vector3<f64>| {
        list.iter()
            .map(|q| (q - p).norm())
            .fold(f64::INFINITY, f64::min)
    };
    let body_a = bodies.tissue.body(a).ok_or("no body a")?;
    let body_b = bodies.tissue.body(b).ok_or("no body b")?;
    let (touch_a, touch_b) = (
        body_a.touch.as_ref().ok_or("a has no surface")?,
        body_b.touch.as_ref().ok_or("b has no surface")?,
    );
    let bound = |body: &biomech::tissue::coupled::TissueBody,
                 cell: usize,
                 lattice: &biomech::tissue::lattice::Lattice| {
        let held: std::collections::HashSet<usize> =
            body.attachments.iter().map(|x| x.node).collect();
        lattice.cells()[cell]
            .nodes
            .iter()
            .filter(|n| held.contains(n))
            .count()
    };
    let positions = bodies.tissue.surface_positions(a);
    let other = biomech::tissue::overlap::DeformedSurface::new(
        &bodies.tissue.surface_positions(b),
        &bodies.bodies[b].triangles,
    )?;
    // The contact's points: the active vertices, then the centres of the
    // triangles whose three corners are active.
    let mut points: Vec<(nalgebra::Vector3<f64>, &str, f64)> = positions
        .iter()
        .enumerate()
        .filter(|(v, _)| touch_a.active[*v])
        .map(|(_, p)| (*p, "vertex", 0.0))
        .collect();
    for corners in &bodies.bodies[a].triangles {
        if corners.iter().all(|&c| touch_a.active[c as usize]) {
            let [p, q, r] = corners.map(|c| positions[c as usize]);
            let longest = (p - q).norm().max((q - r).norm()).max((r - p).norm());
            points.push(((p + q + r) / 3.0, "triangle centre", longest));
        }
    }
    let mut found: Vec<(f64, usize)> = points
        .iter()
        .enumerate()
        .map(|(i, (p, _, _))| (other.depth(p), i))
        .filter(|(depth, _)| *depth > 0.0)
        .collect();
    found.sort_by(|x, y| y.0.total_cmp(&x.0));
    println!(
        "{first} in {second} on {:.0} mm cubes: {} of its {} contact points inside",
        spacing * 1e3,
        found.len(),
        points.len()
    );
    println!(
        "| depth (mm) | at (mm) | point (longest edge, mm) | {first}'s cube: corners bound | \
         {second}'s cube: corners bound | to {first}'s nearest end vertex (mm) | to {second}'s (mm) |"
    );
    println!("|---|---|---|---|---|---|---|");
    for &(depth, i) in found.iter().take(12) {
        let (p, kind, longest) = points[i];
        let cell_a = touch_a
            .lattice
            .embed(&p)
            .ok_or("a point outside its cubes")?
            .cell;
        let in_b = touch_b
            .lattice
            .embed(&p)
            .map_or("outside its cubes".to_string(), |e| {
                format!("{} of 8", bound(body_b, e.cell, &touch_b.lattice))
            });
        println!(
            "| {:.2} | ({:.1}, {:.1}, {:.1}) | {kind} ({:.1}) | {} of 8 | {} | {:.1} | {:.1} |",
            depth * 1e3,
            p.x * 1e3,
            p.y * 1e3,
            p.z * 1e3,
            longest * 1e3,
            bound(body_a, cell_a, &touch_a.lattice),
            in_b,
            nearest(&ends_a, &p) * 1e3,
            nearest(&ends_b, &p) * 1e3,
        );
    }
    Ok(())
}

/// How far neighbouring bodies overlap in the atlas pose, outside their
/// attachment zones, each way, by the independent measure of
/// [`TissueArm::overlap`], beside the radius of each body's reconstructed
/// surface. Run with
/// `cargo test -p biomech_arm --test tissue_muscles -- --ignored --nocapture overlap_in_the_atlas`.
#[test]
#[ignore = "a measurement that takes a minute"]
fn measure_overlap_in_the_atlas_pose() -> TestResult {
    // Tissue round 21: with the staged forearm bodies `TISSUE_FOREARM`
    // names, built as the curl builds them (their own cubes and the
    // interface table's laws), to measure a staged body against its
    // neighbours as built.
    let tissue = common::solver::staged_forearm(TissueDefinition::atlas()?)?;
    // `TISSUE_MUSCLES` builds only those bodies; `TISSUE_SETTLE=1` then
    // removes the overlap (bones and pairs) and measures it again.
    let chosen = std::env::var("TISSUE_MUSCLES").unwrap_or_default();
    let names: Vec<&str> = if chosen.is_empty() {
        tissue.muscles.iter().map(|m| m.name.as_str()).collect()
    } else {
        chosen.split(',').map(str::trim).collect()
    };
    let arm = elbow_arm(&tissue, &names)?;
    let spacing = numbers_from_env("TISSUE_SPACING", &[0.008])[0];
    // `TISSUE_CONTACT=bones` keeps the bodies out of the bones only,
    // `cubes` keeps paired bodies apart cube by cube.
    let how = std::env::var("TISSUE_CONTACT").unwrap_or_default();
    let mut bodies = TissueArm::build(
        &arm,
        &tissue,
        &names,
        &if how == "bones" {
            Contact {
                bones: true,
                muscles: biomech_arm::tissue_arm::MuscleContact::None,
            }
        } else {
            Contact::all()
        },
        &BodySettings::with_spacing(spacing),
        &SolveSettings {
            // `TISSUE_RADIUS` sets the radius factor of the reconstructed
            // surfaces.
            pair_surface_radius: if how == "cubes" {
                None
            } else {
                std::env::var("TISSUE_RADIUS")
                    .ok()
                    .and_then(|text| text.parse().ok())
                    .or(SolveSettings::default().pair_surface_radius)
            },
            // `TISSUE_CONTACT=mesh` keeps them apart against each other's
            // triangles, looking `TISSUE_REACH` cubes (one) from the surface.
            pair_mesh_reach: if how == "mesh" {
                Some(numbers_from_env("TISSUE_REACH", &[1.0])[0])
            } else {
                SolveSettings::default().pair_mesh_reach
            },
            // `TISSUE_PAIR_PENALTY` (pascals per metre) gives the contact
            // between muscles another penalty than its rule.
            pair_stiffness: std::env::var("TISSUE_PAIR_PENALTY")
                .ok()
                .and_then(|text| text.parse().ok()),
            ..SolveSettings::default()
        },
    )?;
    // `TISSUE_TRACE` prints a line after each search of the tissue.
    if std::env::var("TISSUE_TRACE").is_ok() {
        bodies.tissue.trace = Some(|line| println!("TRACE {line}"));
    }
    let table = |bodies: &TissueArm| {
        report_overlap(bodies);
    };
    table(&bodies);
    if std::env::var("TISSUE_SETTLE").as_deref() == Ok("1") {
        let started = Instant::now();
        let q = arm.reference_pose();
        let resting = vec![RESTING; bodies.bodies.len()];
        let (in_bone, in_body, load) = bodies.settle(arm.model.skeleton(), &q, &resting, 6)?;
        println!(
            "settled in {:.0} s: overlap at the start {:.2} mm with bone, {:.2} mm between \
             bodies (as the contacts measure it); afterwards {:.2} mm and {:.2} mm",
            started.elapsed().as_secs_f64(),
            in_bone * 1e3,
            in_body * 1e3,
            load.deepest_in_obstacle * 1e3,
            load.deepest_in_body * 1e3
        );
        table(&bodies);
        // `TISSUE_TURN` (degrees) then turns the relaxed elbow there a
        // degree each 10 ms and measures again.
        if let Some(&target) = numbers_from_env("TISSUE_TURN", &[]).first() {
            let from = q[0].to_degrees();
            let turns = ((target - from).abs().ceil() as usize).max(1);
            let resting = bodies.activations(&resting);
            for turn in 1..=turns {
                let angle = from + (target - from) * turn as f64 / turns as f64;
                bodies
                    .tissue
                    .step(arm.model.skeleton(), &elbow(angle), &resting, 0.01)?;
            }
            println!("turned to {target:.1}°");
            table(&bodies);
        }
    }
    Ok(())
}

/// The table of [`measure_overlap_in_the_atlas_pose`] for the present shape.
fn report_overlap(bodies: &TissueArm) {
    println!("| pair | a in b | b in a | radius of a's surface | radius of b's surface |");
    println!("|---|---|---|---|---|");
    for &(a, b) in &bodies.pairs {
        let depth = |x: usize, y: usize| {
            bodies
                .overlap(x, y)
                .ok()
                .flatten()
                .map_or("none".to_string(), |found| {
                    format!(
                        "{:.2} mm at ({:.1}, {:.1}, {:.1})",
                        found.deepest * 1e3,
                        found.at.x * 1e3,
                        found.at.y * 1e3,
                        found.at.z * 1e3
                    )
                })
        };
        let radius = |x: usize| {
            bodies
                .tissue
                .surface_radius(x)
                .map_or(f64::NAN, |r| r * 1e3)
        };
        // The deformed triangles read as the mesh contact reads them, at
        // the deepest point the independent measure finds.
        let read = |x: usize, y: usize| -> String {
            let Ok(Some(found)) = bodies.overlap(x, y) else {
                return String::new();
            };
            let positions = bodies.tissue.surface_positions(y);
            let vertices: Vec<biomech::tissue::contact::ContactPoint> = (0..positions.len())
                .map(|i| biomech::tissue::contact::ContactPoint {
                    nodes: [i; 8],
                    weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                    area: 0.0,
                })
                .collect();
            let mesh = biomech::tissue::mesh_contact::CarriedMesh::new(
                vertices,
                bodies.bodies[y].triangles.clone(),
            );
            let nothing = biomech::tissue::mesh_contact::SampleSurface::default();
            let contact = biomech::tissue::mesh_contact::MeshContact {
                surface: &nothing,
                other: &mesh,
                settings: biomech::tissue::contact::ContactSettings {
                    stiffness: 1.0,
                    offset: 0.0,
                },
                reach: 0.008,
                multipliers: &[],
                frozen: None,
            };
            // A's contact points as the contact builds them, at A's nodes.
            let nearest = bodies
                .tissue
                .body(x)
                .and_then(|body| body.touch.as_ref())
                .map(|touch| {
                    let (surface, _) =
                        biomech::tissue::contact::ContactSurface::with_triangle_centres(
                            &touch.lattice,
                            &touch.surface,
                            &touch.triangles,
                            0,
                        );
                    let nodes = bodies.tissue.positions(x);
                    surface
                        .points
                        .iter()
                        .map(|point| point.position(nodes))
                        .map(|p| ((p - found.at).norm(), p))
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                });
            let nearest = nearest.flatten();
            format!(
                " (mesh reading there {:?} mm; nearest contact point {:?} mm away, reading {:?} mm)",
                contact.distance(&positions, &found.at).map(|d| d * 1e3),
                nearest.map(|n| n.0 * 1e3),
                nearest.and_then(|n| contact.distance(&positions, &n.1)).map(|d| d * 1e3)
            )
        };
        println!(
            "READ {} – {}:{}{}",
            bodies.bodies[a].name,
            bodies.bodies[b].name,
            read(a, b),
            read(b, a)
        );
        println!(
            "| {} – {} | {} | {} | {:.1} mm | {:.1} mm |",
            bodies.bodies[a].name,
            bodies.bodies[b].name,
            depth(a, b),
            depth(b, a),
            radius(a),
            radius(b)
        );
    }
}

/// Lane T, stage F0: a staged body whose tendon runs on as a line, alone,
/// against its line muscle, with the pull of its origin beside its
/// tendon's tension. Run with `TISSUE_FOREARM` naming the body (default
/// `extensor_carpi_radialis_brevis`, also `TISSUE_MUSCLES`), `TISSUE_SPACINGS`
/// and `TISSUE_OWN_CUBES=no` for a convergence study, and `TISSUE_BONES=0`
/// for the balance: with no bone to press on, the massless body's origin
/// carries its tendon's tension. Asserted to 50 mN, five times the searches'
/// tolerance on a free node (10 mN, `SolveSettings::default`): the free
/// nodes balance to that tolerance, not exactly (judgement; in `biomech`'s
/// `tests/tissue_tendon_line.rs`, searched to 1e-6 N, they agree to 1e-10 N).
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_a_body_whose_tendon_runs_on_as_a_line() -> TestResult {
    let tissue = common::variant::tissue()?;
    let chosen =
        std::env::var("TISSUE_MUSCLES").unwrap_or_else(|_| "extensor_carpi_radialis_brevis".into());
    let spacings = numbers_from_env("TISSUE_SPACINGS", &[0.008]);
    let angles = numbers_from_env("TISSUE_ANGLES", &[11.9, 60.0]);
    let activations = numbers_from_env("TISSUE_ACTIVATIONS", &[RESTING, 0.5]);
    let bones = std::env::var("TISSUE_BONES").as_deref() != Ok("0");
    let mut worst: f64 = 0.0;
    for name in chosen.split(',').map(str::trim) {
        for &spacing in &spacings {
            let started = Instant::now();
            let (bodies, cases) = measure(
                &tissue,
                name,
                spacing,
                &angles,
                &activations,
                |_, bodies, case, load| {
                    let origin: f64 = load.bodies[0]
                        .attachments
                        .iter()
                        .filter(|entry| Some(entry.link) == bodies.bodies[0].origin_link)
                        .map(|entry| entry.force)
                        .sum::<nalgebra::Vector3<f64>>()
                        .norm();
                    let tension: f64 = load.bodies[0].tendons.iter().map(|t| t.tension).sum();
                    let length: f64 = load.bodies[0].tendons.iter().map(|t| t.length).sum();
                    println!(
                        "  {:.1} deg, activation {:.2}: tendon line {tension:.3} N at {:.2} mm, \
                         origin {origin:.3} N ({:+.2e} of the tension)",
                        case.angle,
                        case.activation,
                        length * 1e3,
                        (origin - tension) / tension.max(1e-9)
                    );
                    if !bones {
                        worst = worst.max((origin - tension).abs());
                    }
                },
            )?;
            print_cases(name, spacing, &cases);
            let facts = &bodies.bodies[0].facts;
            let edge = tissue
                .muscle(name)
                .map_or(spacing, |muscle| bodies.settings.spacing_for(muscle));
            println!(
                "{name}: {} nodes, {} cubes on {:.1} mm cubes; {:.0} s\n",
                facts.nodes,
                facts.cubes,
                edge * 1e3,
                started.elapsed().as_secs_f64()
            );
        }
    }
    if !bones {
        assert!(worst < 0.05, "origin and tendon differ by {worst:.4} N");
    }
    Ok(())
}

/// Lane T, round 20: ECRB's staged body (on by default since tissue round
/// 24; the name is kept) turns the elbow as three cadaver
/// arms did. `ettema1998` (Table 2; three embalmed arms, sex and age not
/// given; each muscle replaced by a string from origin to insertion, the
/// moment arm the slope of its length against the elbow angle, flexion
/// positive) measured ECRB's elbow moment arm at the printed angles 70, 95
/// and 120 degrees. Methods 2.1 defines the angle as the included angle,
/// full extension about 180 degrees, so they are 110, 85 and 60 degrees of
/// flexion (judgement: Methods 2.2 calls the range "70-120 deg elbow
/// flexion"; read that way the three arms still flex, from 0.7 to 19.7 mm,
/// and the ranges at 60 and 110 degrees trade places). The body alone, half
/// active, its moment over its tendon's tension, must lie within the three
/// arms' range at each angle: 0.7 to 13.9 mm at 60, 1.3 to 17.0 mm at 85,
/// 3.4 to 19.7 mm at 110 degrees. Run with
/// `cargo measure -p biomech_arm --test tissue_muscles -- --ignored --nocapture ettema`.
#[test]
#[ignore = "a measurement that takes minutes"]
fn the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do() -> TestResult {
    let name = "extensor_carpi_radialis_brevis";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/arm/tissue-forearm.json");
    let staged =
        biomech_arm::tissue_definition::StagedBodies::from_json(&std::fs::read_to_string(&path)?)?;
    let tissue = TissueDefinition::atlas()?.with_staged(&staged, &[name])?;
    let table = common::measurements("a_ettema1998_table2_elbow_forearm_moment_arms.csv")?;
    let angles = [60.0, 85.0, 110.0];
    let mut ranges = Vec::new();
    for flexion in angles {
        let printed = 180.0 - flexion;
        let values: Vec<f64> = table
            .iter()
            .filter(|row| {
                row.get("abbreviation").map(String::as_str) == Some("ECRB")
                    && row.get("motion").map(String::as_str) == Some("elbow flexion-extension")
                    && row
                        .get("joint_angle_orig")
                        .and_then(|a| a.parse::<f64>().ok())
                        == Some(printed)
            })
            .map(|row| common::number(row, "moment_arm_m"))
            .collect::<Result<_, _>>()?;
        assert_eq!(
            values.len(),
            3,
            "three arms at {printed} degrees: {values:?}"
        );
        ranges.push(
            values
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| {
                    (low.min(*v), high.max(*v))
                }),
        );
    }
    let mut found = Vec::new();
    measure(
        &tissue,
        name,
        0.008,
        &angles,
        &[RESTING, 0.5],
        |_, _, case, load| {
            if case.activation > 0.4 {
                let tension = load.bodies[0].tendons.first().map_or(0.0, |t| t.tension);
                found.push((case.angle, load.joint_forces[0], tension));
            }
        },
    )?;
    let mut failures = Vec::new();
    for ((angle, moment, tension), (low, high)) in found.iter().zip(&ranges) {
        let lever = moment / tension.max(1e-9);
        println!(
            "ECRB at {angle:.0} degrees, half active: {moment:+.3} N·m at {tension:.1} N, lever \
             {:+.1} mm; the three arms {:.1} to {:.1} mm",
            lever * 1e3,
            low * 1e3,
            high * 1e3
        );
        if !(*low..=*high).contains(&lever) {
            failures.push(format!(
                "{angle:.0} degrees: {:+.1} mm outside {:.1} to {:.1} mm",
                lever * 1e3,
                low * 1e3,
                high * 1e3
            ));
        }
    }
    assert_eq!(found.len(), angles.len(), "a case was not measured");
    assert!(failures.is_empty(), "{}", failures.join("; "));
    Ok(())
}

/// One angle of [`the_three_heads_of_triceps_turn_the_elbow_as_murrays_ten_arms_do`]:
/// the heads' summed pull on the ulna and their summed elbow moment, beside
/// the line muscles' in the same state.
#[derive(Clone, Debug)]
struct HeadsTogether {
    angle: f64,
    /// Each head: its pull on its insertion (N) and its elbow moment
    /// (bindings and contact with the bones, N·m).
    heads: Vec<(f64, f64)>,
    /// Each head's line muscle: its tension (N) and moment arm (m).
    lines: Vec<(f64, f64)>,
    /// The tissue's elbow moment (N·m), every body together.
    moment: f64,
    deepest_in_bone: f64,
    deepest_in_body: f64,
    iterations: usize,
}

impl HeadsTogether {
    /// The lever of the whole triceps: its elbow moment per newton of the
    /// heads' summed pull, as a tendon-excursion measurement of the whole
    /// muscle reads it (the moment per unit of tension, by virtual work).
    fn lever(&self) -> f64 {
        self.moment / self.heads.iter().map(|h| h.0).sum::<f64>().max(1e-9)
    }

    /// The same for the three line muscles: their summed moment per newton
    /// of their summed tension.
    fn line_lever(&self) -> f64 {
        let tension: f64 = self.lines.iter().map(|l| l.0).sum();
        self.lines.iter().map(|l| l.0 * l.1).sum::<f64>() / tension.max(1e-9)
    }
}

/// Tissue round 21: the three heads of triceps built together on cubes of
/// `spacing`, kept out of the bones and of each other, turned at rest from
/// the atlas pose to each of `angles` (rising), raised together to
/// `activation`, left to settle, measured and relaxed again.
fn measure_the_heads_together(
    tissue: &TissueDefinition,
    names: &[&str],
    spacing: f64,
    angles: &[f64],
    activation: f64,
) -> Result<Vec<HeadsTogether>, Box<dyn Error>> {
    use biomech_arm::tissue_arm::MuscleContact;
    use nalgebra::{Vector3, Vector6};
    let arm = elbow_arm(tissue, names)?;
    let skeleton = arm.model.skeleton();
    let started = Instant::now();
    let mut bodies = TissueArm::build(
        &arm,
        tissue,
        names,
        &Contact {
            bones: true,
            muscles: MuscleContact::Near,
        },
        &body_settings(spacing),
        &SolveSettings::default(),
    )?;
    let resting = vec![RESTING; names.len()];
    let wanted = vec![activation; names.len()];
    let mut now = arm.reference_pose()[0].to_degrees();
    let (in_bone, in_body, _) = bodies.start(skeleton, &elbow(now), &resting)?;
    println!(
        "{} at {:.0} mm, pairs kept apart {}: overlap at the start {:.2} mm with bone, {:.2} mm \
         between them; built and balanced in {:.0} s",
        names.join(", "),
        spacing * 1e3,
        bodies.pairs.len(),
        in_bone * 1e3,
        in_body * 1e3,
        started.elapsed().as_secs_f64()
    );
    let iterations_of =
        |load: &TissueLoad| -> usize { load.bodies.iter().map(|b| b.solve.iterations).sum() };
    // Round F1's diagnostic (`TISSUE_STALL_PROBE=x,y,z`, metres; off
    // unless set): the solver's searches and, on a stall, the parts of the
    // force on the worst nodes are traced during the last angle's hold, and
    // after each of its steps the nodes nearest the point are probed.
    let probe = std::env::var("TISSUE_STALL_PROBE").ok().map(|text| {
        let v: Vec<f64> = text
            .split(',')
            .filter_map(|t| t.trim().parse().ok())
            .collect();
        Vector3::new(v[0], v[1], v[2])
    });
    if probe.is_some() {
        bodies.tissue.trace = Some(|line| {
            if STALL_TRACE.load(std::sync::atomic::Ordering::Relaxed) || line.starts_with("stalled")
            {
                println!("TRACE {line}");
            }
        });
    }
    let mut cases = Vec::new();
    for &target in angles {
        let turns = ((target - now).abs().ceil() as usize).max(1);
        let from = now;
        for turn in 1..=turns {
            let next = from + (target - from) * turn as f64 / turns as f64;
            advance_together(
                &mut bodies,
                skeleton,
                (now, &resting),
                (next, &resting),
                0.01,
                3,
            )
            .map_err(|error| format!("turning to {next:.1}°: {error}"))?;
            now = next;
        }
        let ramps = (((activation - RESTING).abs() / ACTIVATION_STEP).ceil() as usize).max(1);
        let mut current = resting.clone();
        let mut iterations = 0;
        for ramp in 1..=ramps {
            let next: Vec<f64> = resting
                .iter()
                .zip(&wanted)
                .map(|(r, a)| r + (a - r) * ramp as f64 / ramps as f64)
                .collect();
            let load = advance_together(
                &mut bodies,
                skeleton,
                (now, &current),
                (now, &next),
                0.01,
                3,
            )
            .map_err(|error| format!("at {now:.1}°, raising the activation: {error}"))?;
            iterations += iterations_of(&load);
            current = next;
        }
        let mut load = None;
        let mut previous = f64::NAN;
        let last = Some(&target) == angles.last();
        STALL_TRACE.store(
            probe.is_some() && last,
            std::sync::atomic::Ordering::Relaxed,
        );
        for hold in 0..20 {
            let found = advance_together(
                &mut bodies,
                skeleton,
                (now, &current),
                (now, &current),
                0.05,
                3,
            );
            if let (Some(point), true) = (probe, last) {
                let at = match &found {
                    Err(CoupledError::NotConverged { at, .. }) => {
                        Some(Vector3::new(at[0], at[1], at[2]))
                    }
                    _ => None,
                };
                println!(
                    "PROBE hold {hold} at {now:.1}°: {}",
                    match &found {
                        Ok(load) => format!("{} iterations", iterations_of(load)),
                        Err(error) => format!("failed: {error}"),
                    }
                );
                probe_nodes(&bodies, skeleton, now, &current, &at.unwrap_or(point))?;
            }
            let found = found.map_err(|error| format!("held at {now:.1}°: {error}"))?;
            iterations += iterations_of(&found);
            let total = found.joint_forces[0];
            let drift = (total - previous).abs() / total.abs().max(1e-9);
            previous = total;
            load = Some(found);
            if drift < 1e-3 {
                break;
            }
        }
        let load = load.ok_or("no step")?;
        let q = elbow(now);
        let kinematics = skeleton.kinematics(&q)?;
        let spatial = |link: usize, force: &Vector3<f64>, moment: &Vector3<f64>| {
            kinematics.rotation(link).map(|r| {
                let to_link = r.transpose();
                let (m, f) = (to_link * moment, to_link * force);
                Vector6::new(m.x, m.y, m.z, f.x, f.y, f.z)
            })
        };
        let mut heads = Vec::new();
        let mut lines = Vec::new();
        for (index, info) in bodies.bodies.iter().enumerate().take(names.len()) {
            let entry = &load.bodies[index];
            let mut on_links = vec![Vector6::zeros(); skeleton.link_count()];
            for a in &entry.attachments {
                on_links[a.link] += spatial(a.link, &a.force, &a.moment)?;
            }
            for o in &entry.obstacles {
                let link = bodies.tissue.obstacles()[o.obstacle].link;
                on_links[link] += spatial(link, &o.force, &o.moment)?;
            }
            let moment = skeleton.generalized_force(&q, &on_links)?[0];
            heads.push((insertion_pull(&bodies, index, &load), moment));
            let state = arm.model.muscles()[info.line.index]
                .path
                .state(skeleton, &q)?;
            let hill = info
                .line
                .parameters
                .equilibrium(state.length, 0.0, activation)?;
            lines.push((hill.tendon_force, state.moment_arms[0]));
        }
        let case = HeadsTogether {
            angle: now,
            heads,
            lines,
            moment: load.joint_forces[0],
            deepest_in_bone: load.deepest_in_obstacle,
            deepest_in_body: load.deepest_in_body,
            iterations,
        };
        println!(
            "{now:.1}°: lever of the whole triceps {:+.1} mm (line muscles {:+.1} mm); moment \
             {:+.3} N·m; heads (pull, moment, lever; line tension, moment arm): {}; deepest in \
             bone {:.2} mm, in a paired body {:.2} mm; {} iterations; {:.0} s",
            1e3 * case.lever(),
            1e3 * case.line_lever(),
            case.moment,
            case.heads
                .iter()
                .zip(&case.lines)
                .zip(names)
                .map(|(((pull, moment), (tension, arm)), name)| format!(
                    "{name} {pull:.1} N, {moment:+.3} N·m, {:+.1} mm; {tension:.1} N, {:+.1} mm",
                    1e3 * moment / pull.max(1e-9),
                    1e3 * arm
                ))
                .collect::<Vec<_>>()
                .join("; "),
            1e3 * case.deepest_in_bone,
            1e3 * case.deepest_in_body,
            case.iterations,
            started.elapsed().as_secs_f64()
        );
        cases.push(case);
        // Relax again before the elbow turns further.
        let mut relaxed = current.clone();
        for ramp in 1..=ramps {
            let next: Vec<f64> = current
                .iter()
                .zip(&resting)
                .map(|(a, r)| a + (r - a) * ramp as f64 / ramps as f64)
                .collect();
            advance_together(
                &mut bodies,
                skeleton,
                (now, &relaxed),
                (now, &next),
                0.01,
                3,
            )
            .map_err(|error| format!("at {now:.1}°, relaxing: {error}"))?;
            relaxed = next;
        }
    }
    Ok(cases)
}

/// Tissue round 21, like for like with `murray2002` (Table 3; its methods
/// read in full, with `murray2000`'s, the same ten arms): the extension
/// moment arm of triceps brachii **as one muscle**, measured by tendon
/// displacement against elbow angle (`an1984-moment-arms`' method) with one wire under
/// a constant 7.5 N, the triceps' effective origin that of its lateral head
/// and its path held close to the humeral shaft, in ten unembalmed arms of
/// nine cadavers (five arms male, five female; 5 ft 0 in to 6 ft 4 in), the
/// forearm in mid-rotation, the elbow passively flexed from 30° to 120°; the
/// peak of each arm's curve, 23 ± 3 mm (18 to 28 mm), at 44° (31° to 62°).
/// Not the long head alone (tissue round 20 set that one body, 16.5 mm at
/// 60°, against this range).
///
/// The model: the three heads' bodies together on 8 mm cubes (the curl's;
/// `TISSUE_SPACING`), kept out of the bones and of each other, the forearm
/// in the atlas pose (as `atlas_arm.rs`'s comparison of the line muscles
/// with the same table holds it), half active (`TISSUE_ACTIVATIONS`; judged:
/// a body needs tension to take a definite path, as the specimens' muscles
/// had the wire's), at 30°, 44°, 60°, 75°, 90° and 120° (`TISSUE_ANGLES`).
/// The lever is the heads' summed elbow moment over their summed pull on
/// the ulna. Its largest magnitude must lie in the specimens' range and, as
/// for the flexors' peaks in `atlas_arm.rs`, at an angle within 10° of
/// their range of angles.
#[test]
#[ignore = "a measurement that takes about half an hour"]
fn the_three_heads_of_triceps_turn_the_elbow_as_murrays_ten_arms_do() -> TestResult {
    let tissue = common::variant::tissue()?;
    let table = common::measurements("a_murray2002_table3_peak_moment_arms.csv")?;
    let found = common::row(&table, "muscle", "triceps brachii")?;
    let (a, b) = (
        common::number(found, "peak_moment_arm_range_from_m")?.abs(),
        common::number(found, "peak_moment_arm_range_to_m")?.abs(),
    );
    let (low, high) = (a.min(b), a.max(b));
    let mean = common::number(found, "peak_moment_arm_mean_m")?.abs();
    let (first, last) = (
        common::number(found, "angle_of_peak_min_orig")?,
        common::number(found, "angle_of_peak_max_orig")?,
    );
    let names = ["triceps_long", "triceps_lateral", "triceps_medial"];
    let spacing = numbers_from_env("TISSUE_SPACING", &[0.008])[0];
    let angles = numbers_from_env("TISSUE_ANGLES", &[30.0, 44.0, 60.0, 75.0, 90.0, 120.0]);
    let activation = numbers_from_env("TISSUE_ACTIVATIONS", &[0.5])[0];
    let cases = measure_the_heads_together(&tissue, &names, spacing, &angles, activation)?;
    println!(
        "| elbow | whole triceps: body lever | line muscles' lever | long | lateral | medial \
         (body levers) |\n|---|---|---|---|---|---|"
    );
    for case in &cases {
        let head = |i: usize| 1e3 * case.heads[i].1 / case.heads[i].0.max(1e-9);
        println!(
            "| {:.0}° | {:+.1} mm | {:+.1} mm | {:+.1} | {:+.1} | {:+.1} |",
            case.angle,
            1e3 * case.lever(),
            1e3 * case.line_lever(),
            head(0),
            head(1),
            head(2)
        );
    }
    let peak = cases
        .iter()
        .max_by(|x, y| (-x.lever()).total_cmp(&-y.lever()))
        .ok_or("no case")?;
    println!(
        "whole triceps: peak extension lever {:.1} mm at {:.0}°; murray2002's ten arms {:.0} \
         ({:.0} to {:.0}) mm at {first:.0}° to {last:.0}°",
        -1e3 * peak.lever(),
        peak.angle,
        1e3 * mean,
        1e3 * low,
        1e3 * high
    );
    assert!(
        cases.iter().all(|c| c.lever() < 0.0),
        "the triceps must extend the elbow at every angle"
    );
    assert!(
        (low..=high).contains(&-peak.lever()),
        "peak {:.1} mm outside the measured {:.0} to {:.0} mm",
        -1e3 * peak.lever(),
        1e3 * low,
        1e3 * high
    );
    assert!(
        (first - 10.0..=last + 10.0).contains(&peak.angle),
        "peak at {:.0}°, measured {first:.0}° to {last:.0}°",
        peak.angle
    );
    // Elbow round E4: at every angle, within the ten arms' curves of
    // Fig. 5 as read twice (`a_murray2002_fig5_triceps_moment_arms.csv`;
    // each curve straight between its 10° readings), where seven or more
    // arms are plotted there.
    let figure = common::measurements("a_murray2002_fig5_triceps_moment_arms.csv")?;
    let mut curves: std::collections::BTreeMap<String, Vec<(f64, f64)>> = Default::default();
    for r in &figure {
        curves.entry(r["curve"].clone()).or_default().push((
            r["elbow_flexion_orig"].parse::<f64>()?,
            r["moment_arm_m"].parse::<f64>()?.abs(),
        ));
    }
    let mut outside = Vec::new();
    for case in &cases {
        let at: Vec<f64> = curves
            .values()
            .filter_map(|points| {
                points.windows(2).find_map(|w| {
                    let ((a0, v0), (a1, v1)) = (w[0], w[1]);
                    (a0 <= case.angle && case.angle <= a1)
                        .then(|| v0 + (v1 - v0) * (case.angle - a0) / (a1 - a0))
                })
            })
            .collect();
        let (least, most) = at
            .iter()
            .fold((f64::INFINITY, 0.0_f64), |(a, b), &v| (a.min(v), b.max(v)));
        println!(
            "Fig. 5 at {:.0}°: {} arms, {:.1} to {:.1} mm; the whole triceps {:.1} mm",
            case.angle,
            at.len(),
            1e3 * least,
            1e3 * most,
            -1e3 * case.lever()
        );
        if at.len() >= 7 && !(least..=most).contains(&-case.lever()) {
            outside.push(format!("{:.0}°: {:.1} mm", case.angle, -1e3 * case.lever()));
        }
    }
    assert!(
        outside.is_empty(),
        "outside the ten arms of Fig. 5: {outside:?}"
    );
    Ok(())
}

/// The measurement behind acceptance claim A7; see the top of the file for
/// how to run it. Each muscle is measured alone at two lattice spacings, in
/// the atlas pose and at 50° and 90° of elbow flexion, at three activations.
#[test]
#[ignore = "a measurement that takes about an hour"]
fn measure_single_muscles_beside_their_line_muscles() -> TestResult {
    let tissue = common::variant::tissue()?;
    // `TISSUE_MUSCLES` (names separated by commas) measures other muscles
    // than the three of the claim.
    let chosen = std::env::var("TISSUE_MUSCLES")
        .unwrap_or_else(|_| "biceps_long,brachialis,triceps_long".into());
    let muscles: Vec<&str> = chosen.split(',').map(str::trim).collect();
    // `TISSUE_SPACINGS`, `TISSUE_ANGLES` and `TISSUE_ACTIVATIONS` (numbers
    // separated by commas) measure other cases (tissue round 17).
    let spacings = numbers_from_env("TISSUE_SPACINGS", &[0.008, 0.005]);
    let angles = numbers_from_env("TISSUE_ANGLES", &[11.9, 50.0, 90.0]);
    let activations = numbers_from_env("TISSUE_ACTIVATIONS", &[RESTING, 0.5, 1.0]);
    type Outcome = Result<(Vec<Case>, f64, usize), String>;
    let mut outcomes: Vec<(usize, usize, Outcome)> = Vec::new();
    std::thread::scope(|scope| {
        let mut running = Vec::new();
        for (m, name) in muscles.iter().enumerate() {
            for (s, &spacing) in spacings.iter().enumerate() {
                let (tissue, angles, activations) = (&tissue, &angles, &activations);
                running.push((
                    m,
                    s,
                    scope.spawn(move || -> Outcome {
                        let started = Instant::now();
                        let (bodies, cases) =
                            measure(tissue, name, spacing, angles, activations, |_, _, _, _| {})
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

/// Each muscle alone, relaxed, at a series of elbow angles: its passive
/// elbow moment beside its line muscle's, and its leverage by length change
/// (the body's length along its fibres, [`TissueArm::length_along_fibres`],
/// against the line muscle's path) between each two angles. Run with
/// `cargo test -p biomech_arm --features parallel --test tissue_muscles -- --ignored --nocapture passive`
/// (`TISSUE_ANGLES` gives other angles, `TISSUE_MUSCLES` other muscles,
/// `TISSUE_ACTIVATION` another activation than the resting one, and
/// `TISSUE_SPACING` another cube).
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_the_passive_elbow_moment_of_every_muscle() -> TestResult {
    let tissue = common::variant::tissue()?;
    let all: Vec<String> = tissue
        .muscles
        .iter()
        .filter(|muscle| matches!(muscle.insertion.on, AttachedTo::Bone { .. }))
        .map(|muscle| muscle.name.clone())
        .collect();
    let chosen = std::env::var("TISSUE_MUSCLES").unwrap_or_else(|_| all.join(","));
    let names: Vec<&str> = chosen.split(',').map(str::trim).collect();
    let angles = numbers_from_env(
        "TISSUE_ANGLES",
        &[11.9, 30.0, 50.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0],
    );
    type Lengths = Vec<(f64, f64)>;
    let mut outcomes: Vec<Result<(Vec<Case>, Lengths), String>> = Vec::new();
    std::thread::scope(|scope| {
        let running: Vec<_> = names
            .iter()
            .map(|name| {
                let (tissue, angles) = (&tissue, &angles);
                scope.spawn(move || {
                    // Body length along its fibres and line path length.
                    let mut lengths = Vec::new();
                    let inspect = |arm: &Arm, bodies: &TissueArm, case: &Case, _: &TissueLoad| {
                        let line = arm.model.muscles()[bodies.bodies[0].line.index]
                            .path
                            .state(arm.model.skeleton(), &elbow(case.angle))
                            .map_or(f64::NAN, |state| state.length);
                        lengths.push((bodies.length_along_fibres(0).unwrap_or(f64::NAN), line));
                    };
                    let spacing = numbers_from_env("TISSUE_SPACING", &[0.008])[0];
                    // `TISSUE_ACTIVATION` measures at another activation
                    // than the resting one: the leverage by length change
                    // of the active body.
                    let activation = numbers_from_env("TISSUE_ACTIVATION", &[RESTING])[0];
                    measure(tissue, name, spacing, angles, &[activation], inspect)
                        .map(|(_, cases)| (cases, lengths))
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
    println!(
        "| muscle | elbow | body pull | line pull | body moment | line moment | body: moment ÷ \
         pull | body length along fibres | line path |"
    );
    println!("|---|---|---|---|---|---|---|---|---|");
    let mut totals = vec![(0.0, 0.0); angles.len()];
    let mut leverage =
        String::from("| muscle | between | body: −ΔL/Δθ | line: −ΔL/Δθ |\n|---|---|---|---|\n");
    for (name, outcome) in names.iter().zip(&outcomes) {
        match outcome {
            Ok((cases, lengths)) => {
                for (slot, (case, (body, line))) in cases.iter().zip(lengths).enumerate() {
                    println!(
                        "| {name} | {:.1}° | {:.1} N | {:.1} N | {:+.3} N·m | {:+.3} N·m | {:+.1} \
                         mm | {:.2} mm | {:.2} mm |",
                        case.angle,
                        case.body_force,
                        case.line_force,
                        case.body_moment,
                        case.line_moment,
                        1e3 * case.body_moment / case.body_force,
                        1e3 * body,
                        1e3 * line
                    );
                    totals[slot].0 += case.body_moment;
                    totals[slot].1 += case.line_moment;
                }
                for (pair, length) in cases.windows(2).zip(lengths.windows(2)) {
                    let turn = (pair[1].angle - pair[0].angle).to_radians();
                    leverage.push_str(&format!(
                        "| {name} | {:.0}°–{:.0}° | {:+.1} mm | {:+.1} mm |\n",
                        pair[0].angle,
                        pair[1].angle,
                        -1e3 * (length[1].0 - length[0].0) / turn,
                        -1e3 * (length[1].1 - length[0].1) / turn
                    ));
                }
            }
            Err(error) => println!("| {name} | failed: {error} |"),
        }
    }
    for (angle, (body, line)) in angles.iter().zip(&totals) {
        println!("| all | {angle:.1}° | | | {body:+.3} N·m | {line:+.3} N·m | | | |");
    }
    println!("\n{leverage}");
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
    // The committed atlas tissue, the variant `KENOMA_VARIANT` names or the
    // surfaces `TISSUE_PATH` names (tissue round 16).
    let tissue = common::variant::tissue()?;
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
                             {:.1} mm | {:.1} mm | {:.1} mm | {:.1} mm | {:.1} mm | {:+.3} % | {:.2} mm | \
                             {:.2} mm |",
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
                            100.0 * case.volume_change,
                            1e3 * case.deepest_contact,
                            1e3 * case.deepest_any,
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
                         peak force {:.4}; fibre paths through the belly {:.1}, {:.1}, {:.1} mm \
                         (10th, 50th, 90th percentile) |",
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
                        info.facts.path_lengths[0] * 1e3,
                        info.facts.path_lengths[1] * 1e3,
                        info.facts.path_lengths[2] * 1e3,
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
         nearest belly station to the elbow axis | nearest point of the line path | volume \
         change | deepest in bone (contact points) | deepest in bone (any point) |"
    );
    println!(
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"
    );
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

/// The contact points of body 0 of `bodies` that lie inside a bone in pose
/// `q`, as the contact terms see them (vertices and triangle centres that
/// take part in contact, the smooth distance): for each bone the number
/// touching, the area they stand for, the force and the mean pressure; then
/// the `top` deepest, each with its depth, the force on it, its cube's
/// filled fraction and region, how many of the cube's corners are tied
/// ([`biomech::tissue::extension`]) and the largest weight of any unknown
/// in the point's position once the tied corners are replaced by their
/// masters.
fn contact_points_in_bone(
    arm: &Arm,
    bodies: &TissueArm,
    q: &DVector<f64>,
    top: usize,
) -> Result<String, Box<dyn Error>> {
    use biomech::tissue::contact::ContactSurface;
    use std::fmt::Write as _;
    let body = bodies.tissue.body(0).ok_or("no body")?;
    let touch = body.touch.as_ref().ok_or("no contact surface")?;
    let info = &bodies.bodies[0];
    let x = bodies.tissue.positions(0);
    let (mut surface, owners) =
        ContactSurface::with_triangle_centres(&touch.lattice, &touch.surface, &touch.triangles, 0);
    let vertices = touch.surface.points.len();
    let active = |vertex: u32| touch.active.get(vertex as usize).copied() == Some(true);
    let mut keep: Vec<bool> = touch.active.clone();
    keep.extend(owners.iter().map(|c| c.iter().all(|&v| active(v))));
    let kinds: Vec<(bool, usize)> = (0..surface.points.len())
        .map(|i| (i < vertices, i))
        .zip(&keep)
        .filter(|(_, k)| **k)
        .map(|(kind, _)| kind)
        .collect();
    let mut flags = keep.iter();
    surface
        .points
        .retain(|_| flags.next().copied().unwrap_or(false));
    let cell_of: std::collections::HashMap<[usize; 8], usize> = touch
        .lattice
        .cells()
        .iter()
        .enumerate()
        .map(|(i, cell)| (cell.nodes, i))
        .collect();
    let extension = body.solid.extension();
    let tied_entry: std::collections::HashMap<usize, ([usize; 8], [f64; 8])> = extension
        .map(|e| {
            e.tied()
                .iter()
                .map(|t| (t.node, (t.masters, t.weights)))
                .collect()
        })
        .unwrap_or_default();
    let k = bodies.tissue.settings.obstacle_stiffness;
    let kinematics = arm.model.skeleton().kinematics(q)?;
    let mut text = String::new();
    let mut found = Vec::new();
    for (bone, obstacle) in bodies.tissue.obstacles().iter().enumerate() {
        let placed = RigidObstacle {
            distance: &obstacle.distance,
            rotation: *kinematics.rotation(obstacle.link)?,
            translation: *kinematics.origin(obstacle.link)?,
        };
        let (mut count, mut area, mut force, mut tied_force) =
            (0, 0.0, nalgebra::Vector3::zeros(), 0.0);
        let mut magnitude = 0.0;
        for (point, kind) in surface.points.iter().zip(&kinds) {
            let Some((value, gradient, _)) = placed.smooth_distance_at(&point.position(x)) else {
                continue;
            };
            if value >= 0.0 {
                continue;
            }
            let depth = -value;
            let on_point = gradient * (k * point.area * depth);
            count += 1;
            area += point.area;
            force += on_point;
            magnitude += on_point.norm();
            let cell = cell_of.get(&point.nodes).copied().unwrap_or(usize::MAX);
            let tied = point
                .nodes
                .iter()
                .filter(|n| tied_entry.contains_key(n))
                .count();
            if tied > 0 {
                tied_force += on_point.norm();
            }
            // Weights of the unknowns in the point's position.
            let mut coefficients: std::collections::HashMap<usize, f64> = Default::default();
            for (node, weight) in point.nodes.iter().zip(&point.weights) {
                match tied_entry.get(node) {
                    Some((masters, weights)) => {
                        for (m, w) in masters.iter().zip(weights) {
                            *coefficients.entry(*m).or_default() += weight * w;
                        }
                    }
                    None => *coefficients.entry(*node).or_default() += weight,
                }
            }
            let largest = coefficients.values().map(|c| c.abs()).fold(0.0, f64::max);
            let (fill, region) = touch
                .lattice
                .cells()
                .get(cell)
                .map_or((f64::NAN, "?".to_string()), |c| {
                    (c.fill, format!("{:?}", info.regions.get(cell)))
                });
            found.push((
                depth,
                format!(
                    "| {} | {:.2} mm | {} {} | {:.2} mm² | {:.2} N | {:.2} MPa | fill {:.2} {} | {} tied | {:.2} | ({:.1}, {:.1}, {:.1}) mm |",
                    bodies.obstacles[bone],
                    depth * 1e3,
                    if kind.0 { "vertex" } else { "centre" },
                    kind.1,
                    point.area * 1e6,
                    on_point.norm(),
                    k * depth * 1e-6,
                    fill,
                    region,
                    tied,
                    largest,
                    point.position(x).x * 1e3,
                    point.position(x).y * 1e3,
                    point.position(x).z * 1e3,
                ),
            ));
        }
        if count > 0 {
            let _ = writeln!(
                text,
                "CONTACT {} on {}: {count} points touching over {:.1} mm², net force {:.1} N, sum of \
                 magnitudes {:.1} N ({:.0} % through cubes with tied corners), mean pressure {:.2} MPa",
                info.name,
                bodies.obstacles[bone],
                area * 1e6,
                force.norm(),
                magnitude,
                100.0 * tied_force / magnitude.max(1e-30),
                magnitude / area.max(1e-30) * 1e-6
            );
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, line) in found.iter().take(top) {
        let _ = writeln!(text, "CONTACT {line}");
    }
    Ok(text)
}

/// Where contact points enter bone, and what holds them: each chosen
/// muscle alone, at each chosen angle, relaxed and fully active, with
/// [`contact_points_in_bone`] after each state. Run with
/// `cargo test -p biomech_arm --features parallel --test tissue_muscles -- --ignored --nocapture enter_bone`
/// and choose with `TISSUE_MUSCLES`, `TISSUE_ANGLES` (degrees),
/// `TISSUE_SPACING` (metres) and `TISSUE_PRESSURE` (the pressure the
/// penalty is sized for, in pascals).
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_where_contact_points_enter_bone() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    let chosen = std::env::var("TISSUE_MUSCLES")
        .unwrap_or_else(|_| "brachialis,pronator_teres,triceps_lateral".into());
    let names: Vec<&str> = chosen.split(',').map(str::trim).collect();
    let angles = numbers_from_env("TISSUE_ANGLES", &[11.9, 90.0, 110.0]);
    let spacing = numbers_from_env("TISSUE_SPACING", &[0.008])[0];
    let mut outcomes: Vec<Result<String, String>> = Vec::new();
    std::thread::scope(|scope| {
        let running: Vec<_> = names
            .iter()
            .map(|name| {
                let (tissue, angles) = (&tissue, &angles);
                scope.spawn(move || {
                    use std::fmt::Write as _;
                    let mut text = String::new();
                    let inspect = |arm: &Arm, bodies: &TissueArm, case: &Case, load: &TissueLoad| {
                        let _ = writeln!(
                            text,
                            "STATE {name} {:.0} mm {:.1}° a{:.2}: pull {:.1} N (line {:.1} N), deepest \
                             contact point {:.2} mm, any point {:.2} mm, {} iterations",
                            spacing * 1e3,
                            case.angle,
                            case.activation,
                            case.body_force,
                            case.line_force,
                            case.deepest_contact * 1e3,
                            case.deepest_any * 1e3,
                            load.bodies[0].solve.iterations
                        );
                        match contact_points_in_bone(arm, bodies, &elbow(case.angle), 8) {
                            Ok(report) => text.push_str(&report),
                            Err(error) => {
                                let _ = writeln!(text, "CONTACT failed: {error}");
                            }
                        }
                    };
                    measure(tissue, name, spacing, angles, &[RESTING, 1.0], inspect)
                        .map(|_| text)
                        .map_err(|error| format!("{name}: {error}"))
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
    let mut failures = Vec::new();
    for outcome in outcomes {
        match outcome {
            Ok(text) => print!("{text}"),
            Err(error) => failures.push(error),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

/// A point on the elbow's axis and the axis's unit direction (the sense in
/// which flexion turns), in the world, in pose `q`.
fn elbow_axis(
    arm: &Arm,
    q: &DVector<f64>,
) -> Result<(nalgebra::Vector3<f64>, nalgebra::Vector3<f64>), Box<dyn Error>> {
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let link = (0..skeleton.link_count())
        .find(|&link| skeleton.coordinate_of(link) == Some(0))
        .ok_or("no link turns with the elbow")?;
    let axis = skeleton
        .joint_axis(&kinematics, link)?
        .ok_or("the elbow's joint has no axis")?;
    Ok((*kinematics.origin(link)?, axis))
}

/// A list of numbers from the environment variable `name` (separated by
/// commas), or `default`.
fn numbers_from_env(name: &str, default: &[f64]) -> Vec<f64> {
    std::env::var(name)
        .ok()
        .and_then(|text| text.split(',').map(|a| a.trim().parse().ok()).collect())
        .unwrap_or_else(|| default.to_vec())
}

/// The state of body `index`'s fibres, cube by cube over its belly: the
/// volume-weighted mean of the fibre stress over its peak, `h cos α` of
/// [`biomech::tissue::belly`] (the force a station would carry, over the
/// line muscle's peak force, were every fibre in it like this one), and the
/// volume-weighted 10th, 50th and 90th percentiles of the normalised fibre
/// length, from the deformation at each cube's centre.
fn fibre_spread(bodies: &TissueArm, index: usize, activation: f64) -> Option<(f64, [f64; 3])> {
    use biomech::tissue::material::FibreLaw;
    let info = bodies.bodies.get(index)?;
    let body = bodies.tissue.body(index)?;
    let touch = body.touch.as_ref()?;
    let x = bodies.tissue.positions(index);
    let h = touch.lattice.spacing();
    let mut samples = Vec::new();
    let (mut factor, mut volume) = (0.0, 0.0);
    for (cube, cell) in touch.lattice.cells().iter().enumerate() {
        let Some(law) = info.fibres[cube] else {
            continue;
        };
        let mut gradient = nalgebra::Matrix3::zeros();
        for (corner, &node) in cell.nodes.iter().enumerate() {
            let sign = |axis: usize| if (corner >> axis) & 1 == 1 { 1.0 } else { -1.0 };
            let shape = nalgebra::Vector3::new(sign(0), sign(1), sign(2)) / (4.0 * h);
            gradient += x[node] * shape.transpose();
        }
        let stretch = (gradient * body.solid.elements()[cube].fibre).norm();
        let amount = cell.fill * h.powi(3);
        factor += amount * law.response(stretch, activation).stress / law.peak_stress();
        volume += amount;
        samples.push((law.norm_length(stretch), amount));
    }
    samples.sort_by(|a, b| a.0.total_cmp(&b.0));
    let percentile = |share: f64| {
        let mut running = 0.0;
        for (length, amount) in &samples {
            running += amount;
            if running >= share * volume {
                return *length;
            }
        }
        f64::NAN
    };
    (volume > 0.0).then(|| {
        (
            factor / volume,
            [percentile(0.1), percentile(0.5), percentile(0.9)],
        )
    })
}

/// Pictures of body 0 of `bodies` in the state just measured, with the bones
/// it touches, written to the directory `directory`: one looking along the
/// elbow's axis and one across it. The surface is red, the bones grey; the
/// nodes bound at the insertion are blue, at the origin green, elsewhere
/// orange; the line muscle's path is black, the elbow's axis magenta, and the
/// resultant of the insertion's pull a blue line from its centre (1 mm per
/// 10 N).
fn draw_state(
    arm: &Arm,
    bodies: &TissueArm,
    case: &Case,
    insertion_pull: nalgebra::Vector3<f64>,
    directory: &str,
) -> Result<(), Box<dyn Error>> {
    let tissue = TissueDefinition::atlas()?;
    let q = elbow(case.angle);
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(&q)?;
    let info = &bodies.bodies[0];
    let mut scene = pictures::Scene::default();
    for bone in &tissue.bones {
        if !bodies.obstacles.contains(&bone.name) {
            continue;
        }
        let carrier = arm.body(&bone.body).ok_or("no such body")?;
        let mesh = bone.surface.mesh()?;
        let placed = mesh
            .vertices()
            .iter()
            .map(|vertex| arm.carried(carrier, vertex, &kinematics))
            .collect::<Result<Vec<_>, _>>()?;
        scene.mesh(&placed, mesh.triangles(), [215, 210, 195]);
    }
    let surface = bodies.tissue.surface_positions(0);
    scene.mesh(&surface, &info.triangles, [205, 70, 60]);
    scene.focus.clone_from(&surface);
    let x = bodies.tissue.positions(0);
    let body = bodies.tissue.body(0).ok_or("no body")?;
    let mut centre = (nalgebra::Vector3::zeros(), 0.0);
    for attachment in &body.attachments {
        let colour = if Some(attachment.link) == info.insertion_link {
            centre = (centre.0 + x[attachment.node], centre.1 + 1.0);
            [30, 60, 220]
        } else if Some(attachment.link) == info.origin_link {
            [30, 150, 60]
        } else {
            [235, 140, 20]
        };
        scene.dots.push((x[attachment.node], colour, 2));
    }
    let path = arm.model.muscles()[info.line.index]
        .path
        .state(skeleton, &q)?;
    for pair in path.points.windows(2) {
        scene.lines.push((pair[0], pair[1], [0, 0, 0]));
    }
    let (on_axis, axis) = elbow_axis(arm, &q)?;
    scene
        .lines
        .push((on_axis - axis * 0.04, on_axis + axis * 0.04, [200, 0, 200]));
    scene.dots.push((on_axis, [200, 0, 200], 4));
    if centre.1 > 0.0 {
        let from = centre.0 / centre.1;
        scene
            .lines
            .push((from, from + insertion_pull * 1e-4, [30, 60, 220]));
    }
    let up = nalgebra::Vector3::new(0.0, 1.0, 0.0);
    let across = axis.cross(&up).normalize();
    let stem = format!(
        "{directory}/{}-{:.0}mm-{:.0}deg-a{:.2}",
        info.name,
        bodies.settings.spacing * 1e3,
        case.angle,
        case.activation
    );
    pictures::draw(
        &scene,
        &axis,
        &up,
        (1000, 1000),
        std::path::Path::new(&format!("{stem}-along-axis.ppm")),
    )?;
    pictures::draw(
        &scene,
        &across,
        &up,
        (1000, 1000),
        std::path::Path::new(&format!("{stem}-across.ppm")),
    )?;
    Ok(())
}

/// One station's row of [`station_profile`]: the station, its muscle
/// volume, mean normalised fibre length, mean stress over peak, mean cosine
/// to the pull, and its change of length.
type StationRow = (usize, f64, f64, f64, f64, f64);

/// Station by station over body `index`'s muscle cubes: the muscle volume,
/// the volume-weighted mean normalised fibre length, the mean fibre stress
/// over its peak (`h cos α`), and the mean cosine between each cube's
/// deformed fibre direction and `pull(station)`, the direction the rest of
/// the body pulls that station in; and over all its cubes, tendon too, the
/// change of the station's length along its fibres from the reference shape
/// (its thickness times the volume-weighted mean fibre stretch less one).
#[allow(clippy::type_complexity)]
fn station_profile(
    bodies: &TissueArm,
    index: usize,
    activation: f64,
    pull: &dyn Fn(usize) -> Option<nalgebra::Vector3<f64>>,
) -> Option<Vec<StationRow>> {
    use biomech::tissue::material::FibreLaw;
    let info = bodies.bodies.get(index)?;
    let body = bodies.tissue.body(index)?;
    let touch = body.touch.as_ref()?;
    let x = bodies.tissue.positions(index);
    let h = touch.lattice.spacing();
    let count = info.stations.count();
    let mut sums = vec![(0.0, 0.0, 0.0, 0.0); count];
    let mut whole = vec![(0.0, 0.0); count];
    for (cube, cell) in touch.lattice.cells().iter().enumerate() {
        let station = info.station_of_cube[cube];
        let mut gradient = nalgebra::Matrix3::zeros();
        for (corner, &node) in cell.nodes.iter().enumerate() {
            let sign = |axis: usize| if (corner >> axis) & 1 == 1 { 1.0 } else { -1.0 };
            let shape = nalgebra::Vector3::new(sign(0), sign(1), sign(2)) / (4.0 * h);
            gradient += x[node] * shape.transpose();
        }
        let along = gradient * body.solid.elements()[cube].fibre;
        let stretch = along.norm();
        let amount = cell.fill * h.powi(3);
        whole[station].0 += amount;
        whole[station].1 += amount * stretch;
        let Some(law) = info.fibres[cube] else {
            continue;
        };
        let cosine = pull(station).map_or(f64::NAN, |direction| along.dot(&direction) / stretch);
        let entry = &mut sums[station];
        entry.0 += amount;
        entry.1 += amount * law.norm_length(stretch);
        entry.2 += amount * law.response(stretch, activation).stress / law.peak_stress();
        entry.3 += amount * cosine;
    }
    Some(
        sums.iter()
            .zip(&whole)
            .enumerate()
            .filter(|(_, (_, all))| all.0 > 0.0)
            .map(|(station, (entry, all))| {
                let mean = |sum: f64| {
                    if entry.0 > 0.0 {
                        sum / entry.0
                    } else {
                        f64::NAN
                    }
                };
                (
                    station,
                    entry.0,
                    mean(entry.1),
                    mean(entry.2),
                    mean(entry.3),
                    info.stations.thickness[station] * (all.1 / all.0 - 1.0),
                )
            })
            .collect(),
    )
}

/// A fibre path of [`fibre_paths`]: how it ends each way, its length in the
/// reference shape and now, and the distance between its ends in the
/// reference shape and now, in metres.
struct FibrePath {
    back: PathEnd,
    front: PathEnd,
    length: f64,
    length_now: f64,
    span: f64,
    span_now: f64,
}

/// How a fibre path traced through body `index` ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PathEnd {
    /// In a cube with a bound corner.
    Bound,
    /// Through the body's surface (its reference distance turns positive).
    Surface,
    /// Out of the lattice, or after more steps than the body could need.
    Lost,
}

/// Fibre paths of body `index`: streamlines of its reference fibre field
/// traced both ways from the centres of the muscle cubes in the middle third
/// of its belly, in steps of a quarter cube, each followed until it reaches
/// a cube with a bound corner, leaves the surface, or is lost. For each:
/// its two ends, and its length and the distance between its ends in the
/// reference shape and now.
fn fibre_paths(bodies: &TissueArm, index: usize) -> Option<Vec<FibrePath>> {
    let info = bodies.bodies.get(index)?;
    let body = bodies.tissue.body(index)?;
    let touch = body.touch.as_ref()?;
    let distance = touch.distance.as_ref()?;
    let lattice = &touch.lattice;
    let x = bodies.tissue.positions(index);
    let h = lattice.spacing();
    let mut bound_node = vec![false; x.len()];
    for attachment in &body.attachments {
        bound_node[attachment.node] = true;
    }
    let (first, last) = info.belly_stations?;
    let third = (last - first) / 3;
    let seeds: Vec<usize> = (0..lattice.cells().len())
        .filter(|&cube| {
            let station = info.station_of_cube[cube];
            info.fibres[cube].is_some()
                && station >= first + third
                && station <= last - third
                && lattice.cells()[cube].fill > 0.999
        })
        .collect();
    let step = 0.25 * h;
    let limit = (4.0 * info.stations.length() / step) as usize + 10;
    let trace = |start: nalgebra::Vector3<f64>, sense: f64| {
        let mut points = vec![start];
        let mut at = start;
        for _ in 0..limit {
            let Some(place) = lattice.embed(&at) else {
                return (PathEnd::Lost, points);
            };
            if lattice.cells()[place.cell]
                .nodes
                .iter()
                .any(|&n| bound_node[n])
            {
                return (PathEnd::Bound, points);
            }
            if distance.sample(&at).is_some_and(|value| value > 0.0) {
                return (PathEnd::Surface, points);
            }
            at += body.solid.elements()[place.cell].fibre * (sense * step);
            points.push(at);
        }
        (PathEnd::Lost, points)
    };
    let now = |point: &nalgebra::Vector3<f64>| {
        lattice
            .embed(point)
            .map_or(*point, |place| lattice.position(&place, x))
    };
    let mut paths = Vec::new();
    for cube in seeds {
        let centre = lattice.cell_corner(cube) + nalgebra::Vector3::repeat(0.5 * h);
        let (back_end, mut back) = trace(centre, -1.0);
        let (front_end, front) = trace(centre, 1.0);
        back.reverse();
        back.extend(front.into_iter().skip(1));
        let length = |map: &dyn Fn(&nalgebra::Vector3<f64>) -> nalgebra::Vector3<f64>| {
            back.windows(2)
                .map(|pair| (map(&pair[1]) - map(&pair[0])).norm())
                .sum::<f64>()
        };
        let (Some(start), Some(end)) = (back.first(), back.last()) else {
            continue;
        };
        paths.push(FibrePath {
            back: back_end,
            front: front_end,
            length: length(&|point| *point),
            length_now: length(&now),
            span: (end - start).norm(),
            span_now: (now(end) - now(start)).norm(),
        });
    }
    Some(paths)
}

/// One line summing up [`fibre_paths`]: how many paths reach a binding at
/// both ends, and the median ratio of present to reference length and of
/// present to reference distance between the ends, for those and for the
/// others.
fn fibre_path_summary(bodies: &TissueArm, index: usize) -> String {
    let Some(paths) = fibre_paths(bodies, index) else {
        return "no fibre paths".into();
    };
    let median = |mut values: Vec<f64>| {
        values.sort_by(f64::total_cmp);
        values.get(values.len() / 2).copied().unwrap_or(f64::NAN)
    };
    let bound_both =
        |path: &&FibrePath| path.back == PathEnd::Bound && path.front == PathEnd::Bound;
    let whole: Vec<&FibrePath> = paths.iter().filter(bound_both).collect();
    let rest: Vec<&FibrePath> = paths.iter().filter(|path| !bound_both(path)).collect();
    let surface = paths
        .iter()
        .filter(|path| path.back == PathEnd::Surface || path.front == PathEnd::Surface)
        .count();
    let summary =
        |list: &[&FibrePath]| {
            format!(
            "length now ÷ reference {:.3}, ends' distance now ÷ reference {:.3}, reference length \
             {:.1} mm",
            median(list.iter().map(|path| path.length_now / path.length).collect()),
            median(list.iter().map(|path| path.span_now / path.span).collect()),
            1e3 * median(list.iter().map(|path| path.length).collect()),
        )
        };
    format!(
        "{} paths from the middle of the belly: {} reach a binding at both ends ({}); {} end at \
         the surface, {} are lost; the others: {}",
        paths.len(),
        whole.len(),
        summary(&whole),
        surface,
        paths.len() - whole.len() - surface,
        summary(&rest)
    )
}

/// [`fibre_spread`]'s mean fibre stress over its peak and median normalised
/// fibre length, separately for the muscle cubes that are full (filled to
/// 0.99 or more) and those the surface cuts, with the share of the muscle's
/// volume in each.
fn fibre_spread_by_fill(bodies: &TissueArm, index: usize, activation: f64) -> Option<String> {
    use biomech::tissue::material::FibreLaw;
    let info = bodies.bodies.get(index)?;
    let body = bodies.tissue.body(index)?;
    let touch = body.touch.as_ref()?;
    let x = bodies.tissue.positions(index);
    let h = touch.lattice.spacing();
    // (volume, factor sum, lengths) for full and for cut cubes.
    let mut parts = [(0.0, 0.0, Vec::new()), (0.0, 0.0, Vec::new())];
    for (cube, cell) in touch.lattice.cells().iter().enumerate() {
        let Some(law) = info.fibres[cube] else {
            continue;
        };
        let mut gradient = nalgebra::Matrix3::zeros();
        for (corner, &node) in cell.nodes.iter().enumerate() {
            let sign = |axis: usize| if (corner >> axis) & 1 == 1 { 1.0 } else { -1.0 };
            let shape = nalgebra::Vector3::new(sign(0), sign(1), sign(2)) / (4.0 * h);
            gradient += x[node] * shape.transpose();
        }
        let stretch = (gradient * body.solid.elements()[cube].fibre).norm();
        let amount = cell.fill * h.powi(3);
        let part = &mut parts[usize::from(cell.fill < 0.99)];
        part.0 += amount;
        part.1 += amount * law.response(stretch, activation).stress / law.peak_stress();
        part.2.push(law.norm_length(stretch));
    }
    let whole = parts[0].0 + parts[1].0;
    let mut text = String::new();
    for (label, part) in ["full cubes", "cut cubes"].iter().zip(parts.iter_mut()) {
        part.2.sort_by(f64::total_cmp);
        let median = part.2.get(part.2.len() / 2).copied().unwrap_or(f64::NAN);
        text.push_str(&format!(
            "{label}: {:.0} % of the volume, mean h cos α {:.3}, median fibre length {median:.3} | ",
            100.0 * part.0 / whole,
            part.1 / part.0,
        ));
    }
    Some(text)
}

/// Everything the lattice study reports of one body in one state: the row
/// of the refinement table, then (fully active) the slab account and the
/// leverage, as lines of text prefixed by what they are.
fn lattice_report(
    arm: &Arm,
    bodies: &TissueArm,
    case: &Case,
    load: &TissueLoad,
    seconds: f64,
) -> Result<String, Box<dyn Error>> {
    use biomech::tissue::material::FibreLaw;
    use std::fmt::Write as _;
    let info = &bodies.bodies[0];
    let name = info.name.as_str();
    let mm = bodies.settings.spacing * 1e3;
    let tag = format!(
        "{name} {mm:.0} mm {:.0}° a{:.2}",
        case.angle, case.activation
    );
    let q = elbow(case.angle);
    let skeleton = arm.model.skeleton();
    let forces = bodies
        .tissue
        .node_forces(skeleton, &q, &[vec![case.activation]])?
        .into_iter()
        .next()
        .ok_or("no forces")?;
    let slabs = bodies.slab_account(0, &forces).ok_or("no slab account")?;
    let belly = info.belly_stations.ok_or("no belly")?;
    let in_belly: Vec<&biomech_arm::tissue_arm::SlabForce> = slabs
        .iter()
        .filter(|slab| slab.station >= belly.0 && slab.station <= belly.1)
        .collect();
    let least = in_belly
        .iter()
        .map(|slab| slab.carried_after)
        .fold(f64::INFINITY, f64::min);
    let most = in_belly
        .iter()
        .map(|slab| slab.carried_after)
        .fold(0.0, f64::max);
    let near_insertion = in_belly.last().map_or(f64::NAN, |slab| slab.carried_after);
    // The earlier rounds' measure of what a station carries: its reference
    // cross-section times the fibre stress at its mean stretch.
    let law_of = |station: usize| {
        info.fibres
            .iter()
            .zip(&info.station_of_cube)
            .find_map(|(law, &at)| (at == station).then_some(*law).flatten())
    };
    let stations = bodies.belly(0).unwrap_or_default();
    let mut estimate = (f64::INFINITY, 0.0_f64);
    let mut lengths = (f64::INFINITY, 0.0_f64);
    for station in &stations {
        if let Some(law) = law_of(station.station) {
            let force = info.stations.area[station.station]
                * law.response(station.stretch, case.activation).stress;
            estimate = (estimate.0.min(force), estimate.1.max(force));
            let length = law.norm_length(station.stretch);
            lengths = (lengths.0.min(length), lengths.1.max(length));
        }
    }
    let contact = load.contact_joint_forces[0];
    let attached = load.joint_forces[0] - contact;
    let line_arm = case.line_moment / case.line_force;
    let (factor, spread) = fibre_spread(bodies, 0, case.activation).ok_or("no belly")?;
    let peak = info.line.parameters.max_isometric_force;
    let mut text = String::new();
    writeln!(
        text,
        "ROW | {name} | {mm:.0} mm | {} | {:.1}° | {:.2} | {:.1} N | {:.1} N | {:.3} | {:+.2} N·m | \
         {:+.2} N·m | {:+.2} N·m | {:.1} mm | {:.1} mm | {:.1}–{:.1} N | {:.1} N | {:.1}–{:.1} N | \
         {:.2}–{:.2} | {:.2} mm | {:.2} mm | {:+.3} % | {} | {} | {seconds:.0} s | {:.3} | {:.3} | \
         {:.3} | {:.2}, {:.2}, {:.2} | {:.3} |",
        info.facts.nodes,
        case.angle,
        case.activation,
        case.body_force,
        case.line_force,
        case.body_force / case.line_force,
        attached,
        contact,
        case.line_moment,
        1e3 * attached / case.body_force,
        1e3 * line_arm,
        least,
        most,
        near_insertion,
        estimate.0,
        estimate.1,
        lengths.0,
        lengths.1,
        1e3 * case.deepest_contact,
        1e3 * case.deepest_any,
        100.0 * case.volume_change,
        case.iterations,
        case.steps,
        case.line_force / peak,
        factor,
        case.body_force / (peak * factor),
        spread[0],
        spread[1],
        spread[2],
        case.line_norm_length,
    )?;
    writeln!(text, "PATHS {tag} | {} |", fibre_path_summary(bodies, 0))?;
    writeln!(
        text,
        "FILL {tag} | {}",
        fibre_spread_by_fill(bodies, 0, case.activation).unwrap_or_default()
    )?;
    if let Ok(directory) = std::env::var("TISSUE_PICTURES") {
        let pull = load.bodies[0]
            .attachments
            .iter()
            .filter(|entry| Some(entry.link) == info.insertion_link)
            .map(|entry| entry.force)
            .sum();
        draw_state(arm, bodies, case, pull, &directory)?;
    }
    if case.activation < 0.99 {
        return Ok(text);
    }

    // Step 2: where the axial force goes, slab by slab.
    let body = bodies.tissue.body(0).ok_or("no body")?;
    let mut link_of = vec![None; forces.solid.len()];
    for attachment in &body.attachments {
        link_of[attachment.node] = Some(attachment.link);
    }
    let obstacle_names = &bodies.obstacles;
    writeln!(
        text,
        "SLAB {tag} | station | region | nodes bound | tension before | tension after | change | \
         contact {} | binding | residual | sum of external | |carried| | angle of carried to axis |",
        obstacle_names.join(" | contact "),
    )?;
    let region_of = |station: usize| {
        if station < belly.0 {
            "origin tendon"
        } else if station > belly.1 {
            "insertion tendon"
        } else {
            "belly"
        }
    };
    let mut by_obstacle = vec![0.0; obstacle_names.len()];
    let (mut residual, mut biggest_residual) = (0.0, 0.0_f64);
    for slab in &slabs {
        let external: f64 = slab.obstacles.iter().sum::<f64>()
            + slab.bodies
            + slab.ties
            + slab.binding
            + slab.residual;
        let angle = slab
            .carried_vector
            .try_normalize(1e-12)
            .map_or(f64::NAN, |unit| {
                unit.dot(&slab.axis).clamp(-1.0, 1.0).acos()
            });
        let mut line = format!(
            "SLAB {tag} | {} | {} | {} | {:.2} | {:.2} | {:+.2} |",
            slab.station,
            region_of(slab.station),
            slab.bound_nodes,
            slab.carried_before,
            slab.carried_after,
            slab.carried_after - slab.carried_before
        );
        for (sum, value) in by_obstacle.iter_mut().zip(&slab.obstacles) {
            *sum += value;
            write!(line, " {value:+.2} |")?;
        }
        residual += slab.residual;
        biggest_residual = biggest_residual.max(slab.residual.abs());
        writeln!(
            text,
            "{line} {:+.2} | {:+.3} | {:+.2} | {:.1} | {:.0}° |",
            slab.binding,
            slab.residual,
            external,
            slab.carried_vector.norm(),
            angle.to_degrees()
        )?;
    }
    // The fibres of each station: how long, how hard they pull, and how
    // well they line up with the force the station passes on.
    let pull = |station: usize| {
        slabs
            .iter()
            .find(|slab| slab.station == station)
            .and_then(|slab| slab.carried_vector.try_normalize(1e-6))
    };
    let peak_force = info.line.parameters.max_isometric_force;
    writeln!(
        text,
        "FIBRE {tag} | station | muscle volume | mean normalised fibre length | mean h cos α | \
         mean cosine of fibre to pull | F₀ × (h cos α) × cosine | carried | change of length \
         along the fibres | the same, summed from the origin |"
    )?;
    let mut summed = 0.0;
    for (station, volume, length, factor, cosine, change) in
        station_profile(bodies, 0, case.activation, &pull).unwrap_or_default()
    {
        summed += change;
        let carried = slabs
            .iter()
            .find(|slab| slab.station == station)
            .map_or(f64::NAN, |slab| slab.carried_after);
        writeln!(
            text,
            "FIBRE {tag} | {station} | {:.2} cm³ | {length:.3} | {factor:.3} | {cosine:.3} | {:.1} N | \
             {carried:.1} N | {:+.2} mm | {:+.2} mm |",
            volume * 1e6,
            peak_force * factor * cosine,
            change * 1e3,
            summed * 1e3,
        )?;
    }
    // Binding by link, along the axis of each node's slab.
    let axis_of = |station: usize| {
        slabs
            .iter()
            .min_by_key(|slab| slab.station.abs_diff(station))
            .map_or_else(nalgebra::Vector3::zeros, |slab| slab.axis)
    };
    let binding_at = |node: usize| {
        let mut applied = forces.bodies[node] + forces.ties[node];
        for by in &forces.obstacles {
            applied += by[node];
        }
        forces.solid[node] - applied
    };
    let mut by_link: Vec<(usize, f64, nalgebra::Vector3<f64>, usize)> = Vec::new();
    for (node, link) in link_of.iter().enumerate() {
        let Some(link) = *link else { continue };
        let binding = binding_at(node);
        let along = -binding.dot(&axis_of(info.station_of_node[node]));
        match by_link.iter_mut().find(|entry| entry.0 == link) {
            Some(entry) => {
                entry.1 += along;
                entry.2 += binding;
                entry.3 += 1;
            }
            None => by_link.push((link, along, binding, 1)),
        }
    }
    let mut summary = format!(
        "WHERE {tag} | pull at the insertion {:.1} N | largest tension in the belly {most:.1} N, \
         least {least:.1} N |",
        case.body_force
    );
    for (name, value) in obstacle_names.iter().zip(&by_obstacle) {
        write!(summary, " contact {name} {value:+.1} N |")?;
    }
    for (link, along, vector, nodes) in &by_link {
        let role = if Some(*link) == info.origin_link {
            "origin"
        } else if Some(*link) == info.insertion_link {
            "insertion"
        } else {
            "held"
        };
        write!(
            summary,
            " binding {role} (link {link}, {nodes} nodes) {along:+.1} N along, {:.1} N in all |",
            vector.norm()
        )?;
    }
    writeln!(
        text,
        "{summary} residual {residual:+.3} N (largest in a slab {biggest_residual:.3} N) |"
    )?;

    // Step 3: where the leverage goes.
    let (on_axis, axis) = elbow_axis(arm, &q)?;
    let x = bodies.tissue.positions(0);
    let radial = |point: &nalgebra::Vector3<f64>| {
        let offset = point - on_axis;
        (offset - axis * offset.dot(&axis)).norm()
    };
    let path = arm.model.muscles()[info.line.index]
        .path
        .state(skeleton, &q)?;
    let last = path.points.len().checked_sub(1).ok_or("empty path")?;
    let line_pull = (path.points[last.saturating_sub(1)] - path.points[last])
        .try_normalize(1e-12)
        .ok_or("a path of one point")?;
    for role in ["insertion", "origin"] {
        let wanted = if role == "insertion" {
            info.insertion_link
        } else {
            info.origin_link
        };
        let mut bins = [(0_usize, 0.0, 0.0); 4];
        let (mut total, mut moment) = (nalgebra::Vector3::zeros(), 0.0);
        let mut nodes = Vec::new();
        for (node, link) in link_of.iter().enumerate() {
            if link.is_none() || *link != wanted {
                continue;
            }
            // Force the tissue applies to the bone at this node.
            let on_bone = -binding_at(node);
            let turn = (x[node] - on_axis).cross(&on_bone).dot(&axis);
            let distance = radial(&x[node]);
            let bin = ((distance * 1e3 / 10.0) as usize).min(3);
            bins[bin].0 += 1;
            bins[bin].1 += on_bone.norm();
            bins[bin].2 += turn;
            total += on_bone;
            moment += turn;
            nodes.push((node, distance, on_bone, turn));
        }
        if nodes.is_empty() {
            continue;
        }
        let across = total - axis * total.dot(&axis);
        let angle = total.try_normalize(1e-12).map_or(f64::NAN, |unit| {
            unit.dot(&line_pull).clamp(-1.0, 1.0).acos()
        });
        let mut line = format!(
            "LEVER {tag} | {role} | {} nodes | resultant {:.1} N | moment about the elbow {moment:+.3} \
             N·m | its arm {:.1} mm | line of the resultant from the axis {:.1} mm | angle to the \
             line muscle's last segment {:.0}° | line moment arm {:.1} mm |",
            nodes.len(),
            total.norm(),
            1e3 * moment / total.norm(),
            1e3 * moment / across.norm(),
            angle.to_degrees(),
            1e3 * line_arm,
        );
        for (index, (count, force, turn)) in bins.iter().enumerate() {
            let label = ["0–10", "10–20", "20–30", "30+"][index];
            write!(
                line,
                " {label} mm from the axis: {count} nodes, {force:.1} N, {turn:+.3} N·m |"
            )?;
        }
        writeln!(text, "{line}")?;
        if std::env::var("TISSUE_NODES").is_ok() {
            for (node, distance, on_bone, turn) in nodes {
                writeln!(
                    text,
                    "NODE {tag} | {role} | {node} | {:.1} mm from the axis | ({:+.2}, {:+.2}, \
                     {:+.2}) N | {:.2} N | {turn:+.4} N·m | position ({:.4}, {:.4}, {:.4}) m |",
                    1e3 * distance,
                    on_bone.x,
                    on_bone.y,
                    on_bone.z,
                    on_bone.norm(),
                    x[node].x,
                    x[node].y,
                    x[node].z,
                )?;
            }
        }
    }
    let kinematics = skeleton.kinematics(&q)?;
    for (index, obstacle) in load.bodies[0].obstacles.iter().enumerate() {
        let link = bodies.tissue.obstacles()[index].link;
        let about = *kinematics.origin(link)?;
        // Moment about the elbow axis of the contact force on this bone.
        let turn = (obstacle.moment + (about - on_axis).cross(&obstacle.force)).dot(&axis);
        writeln!(
            text,
            "LEVER {tag} | contact {} | {:.1} N | {} points | moment about the elbow axis {turn:+.3} \
             N·m |",
            obstacle_names[index],
            obstacle.force.norm(),
            obstacle.touching
        )?;
    }
    Ok(text)
}

/// How the bodies change as the lattice is refined: each chosen muscle alone,
/// the elbow held at each chosen angle, relaxed and fully active, on each
/// chosen spacing; with the slab account of where the axial force goes and
/// the leverage of the bound nodes when fully active. Run with
/// `cargo test -p biomech_arm --features parallel --test tissue_muscles -- --ignored --nocapture lattice`
/// and choose with `TISSUE_MUSCLES`, `TISSUE_SPACINGS` (mm), `TISSUE_ANGLES`
/// (degrees), `TISSUE_TURN` (degrees per step), `TISSUE_RAMP` (activation per
/// step) and `TISSUE_NODES` (set it to list every bound node).
#[test]
#[ignore = "a measurement that takes hours"]
fn measure_how_the_bodies_change_with_the_lattice() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    let chosen = std::env::var("TISSUE_MUSCLES")
        .unwrap_or_else(|_| "brachialis,biceps_long,triceps_long".into());
    let muscles: Vec<&str> = chosen.split(',').map(str::trim).collect();
    let spacings = numbers_from_env("TISSUE_SPACINGS", &[8.0, 6.0, 5.0, 4.0]);
    let angles = numbers_from_env("TISSUE_ANGLES", &[11.9, 90.0, 110.0]);
    let pace = Pace {
        turn: numbers_from_env("TISSUE_TURN", &[1.0])[0],
        activation: numbers_from_env("TISSUE_RAMP", &[ACTIVATION_STEP])[0],
    };
    println!(
        "ROW | muscle | cube | nodes | elbow | activation | body pull | line pull | body ÷ line | \
         moment: attachments | moment: contact with bone | line moment | moment arm: \
         attachments | line moment arm | tension along the belly (least–most) | tension at the \
         belly's insertion end | earlier estimate of what the stations carry | normalised fibre \
         length (shortest–longest station) | deepest in bone (contact points) | deepest in bone \
         (any point) | volume change | iterations | steps | time to reach the state | line pull \
         ÷ peak force | body: mean fibre stress ÷ peak stress (h cos α) | body pull ÷ (peak force × \
         that mean) | body: normalised fibre length, 10th, 50th, 90th percentile by volume | line: \
         normalised fibre length |"
    );
    let mut failures = Vec::new();
    std::thread::scope(|scope| {
        let mut running = Vec::new();
        for name in &muscles {
            for &spacing in &spacings {
                let (tissue, angles) = (&tissue, &angles);
                running.push(scope.spawn(move || -> Result<(), String> {
                    let mut since = Instant::now();
                    let inspect =
                        |arm: &Arm, bodies: &TissueArm, case: &Case, load: &TissueLoad| {
                            let seconds = since.elapsed().as_secs_f64();
                            match lattice_report(arm, bodies, case, load, seconds) {
                                Ok(text) => print!("{text}"),
                                Err(error) => println!("FAILED {name} {spacing} mm: {error}"),
                            }
                            since = Instant::now();
                        };
                    let started = Instant::now();
                    measure_at_pace(
                        tissue,
                        name,
                        spacing * 1e-3,
                        angles,
                        &[RESTING, 1.0],
                        pace,
                        inspect,
                    )
                    .map_err(|error| format!("{name} at {spacing} mm: {error}"))?;
                    println!(
                        "DONE {name} {spacing} mm in {:.0} s",
                        started.elapsed().as_secs_f64()
                    );
                    Ok(())
                }));
            }
        }
        for handle in running {
            if let Err(error) = handle
                .join()
                .unwrap_or_else(|_| Err("the measurement panicked".into()))
            {
                println!("FAILED {error}");
                failures.push(error);
            }
        }
    });
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

/// What building a body finds on each lattice: its belly and tendons, the
/// belly law's κ, its cross-sections and its share of cut cubes. Run with
/// `cargo test -p biomech_arm --test tissue_muscles -- --ignored --nocapture building`.
#[test]
#[ignore = "a measurement that takes a minute"]
fn measure_what_building_finds_on_each_lattice() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    let chosen = std::env::var("TISSUE_MUSCLES")
        .unwrap_or_else(|_| "brachialis,biceps_long,triceps_long".into());
    let names: Vec<&str> = chosen.split(',').map(str::trim).collect();
    let arm = elbow_arm(&tissue, &names)?;
    println!(
        "| muscle | cube | nodes | bound (origin, insertion) | belly | origin tendon | insertion \
         tendon | κ | mean belly area | smallest | largest | muscle volume in cut cubes | whole \
         cubes | outer nodes tied | outer nodes left free | cubes no whole cube reaches | tendon \
         volume in cubes no whole cube reaches |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for name in &names {
        for spacing in numbers_from_env("TISSUE_SPACINGS", &[8.0, 6.0, 5.0, 4.0, 3.0]) {
            let muscle = tissue.muscle(name).ok_or("no muscle")?;
            let body = biomech_arm::tissue_arm::MuscleBody::build(
                &arm,
                &tissue,
                muscle,
                &BodySettings::with_spacing(spacing * 1e-3),
            )?;
            let facts = &body.facts;
            let cube = body.lattice.spacing().powi(3);
            let bound: Vec<usize> = body.attachments.iter().map(|a| a.node).collect();
            let aggregation = biomech::tissue::extension::Aggregation::of(&body.lattice, &bound)?;
            let (mut cut, mut all) = (0.0, 0.0);
            let (mut tendon_unreached, mut tendon) = (0.0, 0.0);
            for ((cell, region), root) in body
                .lattice
                .cells()
                .iter()
                .zip(&body.regions.cells)
                .zip(&aggregation.roots)
            {
                if *region == biomech::tissue::regions::Region::Muscle {
                    all += cell.fill * cube;
                    if cell.fill < 0.99 {
                        cut += cell.fill * cube;
                    }
                } else {
                    tendon += cell.fill * cube;
                    if root.is_none() {
                        tendon_unreached += cell.fill * cube;
                    }
                }
            }
            println!(
                "| {name} | {spacing:.0} mm | {} | {}, {} | {:.1} mm | {:.1} mm | {:.1} mm | {:.3} | \
                 {:.2} cm² | {:.2} cm² | {:.2} cm² | {:.0} % | {} | {} | {} | {} | {:.0} % |",
                facts.nodes,
                facts.origin_nodes,
                facts.insertion_nodes,
                facts.belly * 1e3,
                facts.origin_tendon * 1e3,
                facts.insertion_tendon * 1e3,
                facts.length_gain,
                facts.mean_belly_area * 1e4,
                facts.smallest_belly_area * 1e4,
                facts.largest_area * 1e4,
                100.0 * cut / all,
                aggregation.interior_count(),
                aggregation.extension.tied().len(),
                aggregation.free_outer.len(),
                aggregation.unreached_count(),
                100.0 * tendon_unreached / tendon.max(f64::MIN_POSITIVE),
            );
        }
    }
    Ok(())
}

/// How body 0 of `bodies` turns the elbow in the state just measured, in the
/// plane the elbow turns in. Positions are given in a frame at the elbow's
/// axis: `s` along the forearm (toward the centre of the insertion's bound
/// nodes, square to the axis), `n` square to it and to the axis (the axis
/// crossed with the forearm's direction) and `w` along the axis, in
/// millimetres; a force's moment about the axis is `s F_n − n F_s`. The
/// lines give: the moment of the insertion's binding and of the contact
/// with each bone, beside the tissue's own account of the joint force; the
/// contact with each forearm bone summed in 20 mm bands along the forearm;
/// for every third station the centre of its nodes, the tension carried
/// across its insertion-side face and the moment that force has about the
/// axis (from the forces on every node beyond the cut), with their ratio,
/// the lever of the tension where it crosses that station; the extent of
/// the bound origin up the humerus; and the line muscle's path.
fn turning_report(
    arm: &Arm,
    bodies: &TissueArm,
    case: &Case,
    load: &TissueLoad,
) -> Result<String, Box<dyn Error>> {
    use nalgebra::Vector3;
    use std::fmt::Write as _;
    let info = &bodies.bodies[0];
    let body = bodies.tissue.body(0).ok_or("no body")?;
    let q = elbow(case.angle);
    let skeleton = arm.model.skeleton();
    let forces = bodies
        .tissue
        .node_forces(skeleton, &q, &[vec![case.activation]])?
        .into_iter()
        .next()
        .ok_or("no forces")?;
    let x = bodies.tissue.positions(0);
    let (on_axis, u) = elbow_axis(arm, &q)?;
    if let Ok(directory) = std::env::var("TISSUE_DUMP") {
        let lattice = &body.touch.as_ref().ok_or("no surface")?.lattice;
        let ends = |link| -> Vec<usize> {
            let on = body.attachments.iter().filter(|a| Some(a.link) == link);
            on.map(|a| a.node).collect()
        };
        let cells: Vec<_> = lattice
            .cells()
            .iter()
            .enumerate()
            .map(|(cell, cube)| {
                let a = body.solid.elements()[cell].fibre;
                serde_json::json!({
                    "nodes": cube.nodes, "fill": cube.fill, "fibre": [a.x, a.y, a.z],
                    "region": format!("{:?}", info.regions[cell]),
                    "peak_stress": info.fibres[cell].as_ref().map(|law| law.peak_stress()),
                    // Normalised fibre length as built, and optimal lengths of
                    // fibre per unit of stretch (the path over the optimum).
                    "built_norm": info.fibres[cell].as_ref().map(|law| law.norm_length(1.0)),
                    "gain": info.fibres[cell].as_ref().map(|law| law.length_gain()),
                })
            })
            .collect();
        let points = |of: &[Vector3<f64>]| of.iter().map(|p| [p.x, p.y, p.z]).collect::<Vec<_>>();
        let dump = serde_json::json!({
            "reference": points(lattice.nodes()), "now": points(x), "cells": cells,
            "station": info.station_of_node, "insertion": ends(info.insertion_link),
            "origin": ends(info.origin_link),
            "forces": points(&forces.solid),
        });
        std::fs::write(
            format!("{directory}/{}-{:.0}-{}.json", info.name, case.angle, case.activation),
            serde_json::to_string(&dump)?,
        )?;
    }
    let insertion: Vec<usize> = body
        .attachments
        .iter()
        .filter(|a| Some(a.link) == info.insertion_link)
        .map(|a| a.node)
        .collect();
    let origin: Vec<usize> = body
        .attachments
        .iter()
        .filter(|a| Some(a.link) == info.origin_link)
        .map(|a| a.node)
        .collect();
    let centroid = |nodes: &[usize]| {
        nodes.iter().map(|&n| x[n]).sum::<Vector3<f64>>() / nodes.len().max(1) as f64
    };
    let square = |v: Vector3<f64>| v - u * v.dot(&u);
    // Lane T, round 20: a body whose tendon runs on as a line has no bound
    // insertion; the forearm's direction is then toward the line's first
    // point (where the tendon line meets the line muscle's path).
    let tendon = load.bodies[0].tendons.first().copied();
    // Tissue round T30: an insertion held by an anchor over its footprint
    // pulls the bone at the footprint's points (each with its pull).
    let kinematics = skeleton.kinematics(&q)?;
    let mut anchored: Vec<(Vector3<f64>, Vector3<f64>)> = Vec::new();
    let mut anchor_separation = 0.0_f64;
    if let Some(touch) = body.touch.as_ref() {
        for anchor in bodies.tissue.anchors().filter(|a| a.body == 0) {
            for point in &anchor.points {
                let at = kinematics.point(anchor.link, &point.location)?;
                let separation = touch.lattice.position(&point.point, x) - at;
                anchor_separation = anchor_separation.max(separation.norm());
                anchored.push((at, separation * (anchor.stiffness * point.area)));
            }
        }
    }
    let toward = match (insertion.is_empty(), tendon, anchored.is_empty()) {
        (true, Some(t), _) => t.end - t.direction * t.span,
        (true, None, false) => {
            anchored.iter().map(|(at, _)| at).sum::<Vector3<f64>>() / anchored.len() as f64
        }
        _ => centroid(&insertion),
    };
    let e_s = square(toward - on_axis)
        .try_normalize(1e-12)
        .ok_or("insertion on the axis")?;
    let e_n = u.cross(&e_s);
    let frame = |p: &Vector3<f64>| {
        let d = p - on_axis;
        (1e3 * d.dot(&e_s), 1e3 * d.dot(&e_n), 1e3 * d.dot(&u))
    };
    let moment = |p: &Vector3<f64>, f: &Vector3<f64>| (p - on_axis).cross(f).dot(&u);
    let axis_distance = |p: &Vector3<f64>| square(p - on_axis).norm();
    // Forces carried from tied nodes to the nodes they follow, for the
    // bindings (moments are the same either way: the carrying is exact for
    // a rigid motion).
    let mut solid = forces.solid.clone();
    body.solid.carry(&mut solid);
    let mut applied = vec![Vector3::zeros(); x.len()];
    for list in &forces.obstacles {
        let mut carried = list.clone();
        body.solid.carry(&mut carried);
        for (sum, f) in applied.iter_mut().zip(carried) {
            *sum += f;
        }
    }
    let mut text = String::new();
    let tag = format!(
        "{} {:.0} mm {:.0}° a{:.2}",
        info.name,
        bodies.settings.spacing * 1e3,
        case.angle,
        case.activation
    );
    // The insertion: what the bound nodes pull the bone with.
    let (mut f_ins, mut m_ins) = (Vector3::zeros(), 0.0);
    for &n in &insertion {
        let on_bone = applied[n] - solid[n];
        f_ins += on_bone;
        m_ins += moment(&x[n], &on_bone);
    }
    for (at, pull) in &anchored {
        f_ins += pull;
        m_ins += moment(at, pull);
    }
    if !anchored.is_empty() {
        let (s, nn, w) = frame(&toward);
        writeln!(
            text,
            "TURN {tag} | anchor: {} points over {:.1} mm², their centre at ({s:.1}, {nn:.1}, \
             {w:.1}) mm, {:.1} mm from the axis; pull {:.1} N, largest separation {:.3} mm |",
            anchored.len(),
            1e6 * bodies
                .tissue
                .anchors()
                .filter(|a| a.body == 0)
                .map(|a| a.area())
                .sum::<f64>(),
            1e3 * axis_distance(&toward),
            f_ins.norm(),
            1e3 * anchor_separation,
        )?;
    }
    let (s, nn, w) = frame(&centroid(&insertion));
    writeln!(
        text,
        "TURN {tag} | joint force {:+.3} N·m (contact {:+.3}) | insertion pull {:.1} N, (s, n, w) \
         components ({:+.2}, {:+.2}, {:+.2}), moment {:+.3} N·m, lever {:+.1} mm, its {} bound nodes' \
         centre at ({s:.1}, {nn:.1}, {w:.1}) mm |",
        load.joint_forces[0],
        load.contact_joint_forces[0],
        f_ins.norm(),
        f_ins.dot(&e_s) / f_ins.norm(),
        f_ins.dot(&e_n) / f_ins.norm(),
        f_ins.dot(&u) / f_ins.norm(),
        m_ins,
        1e3 * m_ins / f_ins.norm(),
        insertion.len(),
    )?;
    let mut forearm_moment = m_ins;
    // The tendon line: its pull on the forearm at its first point, toward
    // the body's cut end, and the moment of that pull about the axis (the
    // path beyond pulls only the forearm and the hand, which turn together
    // in these measurements, so its own forces add no moment).
    if let Some(t) = tendon {
        let anchor = t.end - t.direction * t.span;
        let pull = t.direction * t.tension;
        let m_t = moment(&anchor, &pull);
        forearm_moment += m_t;
        let (sa, na, wa) = frame(&anchor);
        let (se, ne, we) = frame(&t.end);
        writeln!(
            text,
            "TURN {tag} | tendon line {:.1} N, {:.1} mm long ({:.1} mm from its end to its first \
             point) | first point ({sa:.1}, {na:.1}, {wa:.1}) mm, end ({se:.1}, {ne:.1}, {we:.1}) \
             mm | direction (s, n, w) ({:+.3}, {:+.3}, {:+.3}) | moment on the forearm {m_t:+.3} \
             N·m, lever {:+.1} mm |",
            t.tension,
            1e3 * t.length,
            1e3 * t.span,
            t.direction.dot(&e_s),
            t.direction.dot(&e_n),
            t.direction.dot(&u),
            1e3 * m_t / t.tension.max(1e-12),
        )?;
    }
    // Lane T, round 20: `TISSUE_NODE` (the body's own numbering) describes
    // a node: where it lies, the cubes it is a corner of, its share in a
    // tendon line's end.
    if let Ok(Ok(node)) = std::env::var("TISSUE_NODE").map(|text| text.parse::<usize>()) {
        if let (Some(p), Some(touch)) = (x.get(node), body.touch.as_ref()) {
            let (sn, nn, wn) = frame(p);
            let cubes: Vec<String> = touch
                .lattice
                .cells()
                .iter()
                .enumerate()
                .filter(|(_, cell)| cell.nodes.contains(&node))
                .map(|(index, cell)| format!("{:.2} {:?}", cell.fill, info.regions[index]))
                .collect();
            let shares: Vec<String> = bodies
                .tissue
                .tendon_lines()
                .filter(|line| line.body == 0)
                .filter_map(|line| line.node_shares(&touch.lattice).ok())
                .map(|shares| {
                    shares
                        .iter()
                        .find(|(n, _)| *n == node)
                        .map_or("none".into(), |(_, share)| format!("{share:.4}"))
                })
                .collect();
            writeln!(
                text,
                "TURN {tag} | node {node} at ({sn:.1}, {nn:.1}, {wn:.1}) mm, station {}, corner of \
                 {} cubes (fill, region: {}), share in the tendon lines' ends {}, residual \
                 material force {:.4} N |",
                info.station_of_node[node],
                cubes.len(),
                cubes.join("; "),
                shares.join(", "),
                forces.solid[node].norm(),
            )?;
        }
    }
    // Lane T, round 20: a tendon of origin pulls the humerus at its place,
    // toward the body (its moment on the humerus; the forearm takes minus
    // it, less the contact with the humerus, by the body's balance).
    if let Some(t) = load.bodies[0].tendons.get(1) {
        let place = t.end - t.direction * t.span;
        let m_o = moment(&place, &(t.direction * t.tension));
        let (sp, np, wp) = frame(&place);
        let (se, ne, we) = frame(&t.end);
        writeln!(
            text,
            "TURN {tag} | tendon of origin {:.1} N, {:.1} mm from its place to its end | place \
             ({sp:.1}, {np:.1}, {wp:.1}) mm, end ({se:.1}, {ne:.1}, {we:.1}) mm | direction (s, n, \
             w) ({:+.3}, {:+.3}, {:+.3}) | moment on the humerus {m_o:+.3} N·m, lever {:+.1} mm |",
            t.tension,
            1e3 * t.span,
            t.direction.dot(&e_s),
            t.direction.dot(&e_n),
            t.direction.dot(&u),
            1e3 * m_o / t.tension.max(1e-12),
        )?;
    }
    // The origin: what the bound nodes pull the humerus with, and the
    // moment of that pull about the axis (by the body's balance the forearm
    // takes minus the moment of everything the body does to the humerus).
    if !origin.is_empty() {
        let (mut f_org, mut m_org) = (Vector3::zeros(), 0.0);
        for &n in &origin {
            let on_bone = applied[n] - solid[n];
            f_org += on_bone;
            m_org += moment(&x[n], &on_bone);
        }
        let (so, no, wo) = frame(&centroid(&origin));
        writeln!(
            text,
            "TURN {tag} | origin binding on the humerus {:.1} N, (s, n, w) components ({:+.2}, \
             {:+.2}, {:+.2}), moment {m_org:+.3} N·m, lever {:+.1} mm; its {} bound nodes' centre \
             at ({so:.1}, {no:.1}, {wo:.1}) mm |",
            f_org.norm(),
            f_org.dot(&e_s) / f_org.norm().max(1e-12),
            f_org.dot(&e_n) / f_org.norm().max(1e-12),
            f_org.dot(&u) / f_org.norm().max(1e-12),
            1e3 * m_org / f_org.norm().max(1e-12),
            origin.len(),
        )?;
    }
    for (bone, list) in forces.obstacles.iter().enumerate() {
        let (mut total, mut m, mut weighted, mut weight, mut count) =
            (Vector3::zeros(), 0.0, Vector3::zeros(), 0.0, 0);
        let mut bands: std::collections::BTreeMap<i64, (f64, f64, f64)> = Default::default();
        for (n, f) in list.iter().enumerate() {
            if f.norm() < 1e-9 {
                continue;
            }
            let on_bone = -f;
            total += on_bone;
            let mn = moment(&x[n], &on_bone);
            m += mn;
            weighted += x[n] * f.norm();
            weight += f.norm();
            count += 1;
            let band = (frame(&x[n]).0 / 20.0).floor() as i64;
            let entry = bands.entry(band).or_default();
            entry.0 += on_bone.norm();
            entry.1 += mn;
            entry.2 += frame(&x[n]).1 * on_bone.norm();
        }
        // A bone turns with the elbow when its place changes as the elbow
        // turns.
        let link = bodies.tissue.obstacles()[bone].link;
        let turned = skeleton.kinematics(&elbow(case.angle + 1.0))?;
        let moves = (turned.origin(link)? - skeleton.kinematics(&q)?.origin(link)?).norm() > 1e-9
            || turned.rotation(link)? != skeleton.kinematics(&q)?.rotation(link)?;
        if moves {
            forearm_moment += m;
        }
        if count == 0 {
            continue;
        }
        let (s, nn, w) = frame(&(weighted / weight));
        writeln!(
            text,
            "TURN {tag} | contact on {} ({}): {count} nodes, net {:.1} N (sum {:.1} N), (s, n, w) \
             components ({:+.1}, {:+.1}, {:+.1}) N, moment {:+.3} N·m, centre of pressure ({s:.1}, \
             {nn:.1}, {w:.1}) mm |",
            bodies.obstacles[bone],
            if moves {
                "turns with the elbow"
            } else {
                "held"
            },
            total.norm(),
            weight,
            total.dot(&e_s),
            total.dot(&e_n),
            total.dot(&u),
            m,
        )?;
        if moves {
            for (band, (sum, mb, nsum)) in &bands {
                writeln!(
                    text,
                    "TURN {tag} | {} band s {}–{} mm: {sum:.1} N, moment {mb:+.3} N·m, mean n {:.1} mm |",
                    bodies.obstacles[bone],
                    band * 20,
                    band * 20 + 20,
                    nsum / sum.max(1e-12)
                )?;
            }
        }
    }
    writeln!(
        text,
        "TURN {tag} | moment on the forearm from these forces {forearm_moment:+.3} N·m |"
    )?;
    // Cube by cube over the belly, each cube by its own law: how far its
    // fibres are from their optimal length, by volume.
    {
        let touch = body.touch.as_ref().ok_or("no lattice")?;
        let h = touch.lattice.spacing();
        let mut samples = Vec::new();
        for (cube, cell) in touch.lattice.cells().iter().enumerate() {
            let Some(law) = info.fibres[cube] else {
                continue;
            };
            let mut gradient = nalgebra::Matrix3::zeros();
            for (corner, &node) in cell.nodes.iter().enumerate() {
                let sign = |axis: usize| if (corner >> axis) & 1 == 1 { 1.0 } else { -1.0 };
                gradient +=
                    x[node] * (Vector3::new(sign(0), sign(1), sign(2)) / (4.0 * h)).transpose();
            }
            let stretch = (gradient * body.solid.elements()[cube].fibre).norm();
            let centre = cell.nodes.iter().map(|&n| x[n]).sum::<Vector3<f64>>() / 8.0;
            samples.push((
                law.norm_length(stretch),
                cell.fill * h.powi(3),
                law.length_gain(),
                centre,
                cube,
            ));
        }
        samples.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total: f64 = samples.iter().map(|s| s.1).sum();
        let percentile = |share: f64| {
            let mut running = 0.0;
            samples
                .iter()
                .find(|s| {
                    running += s.1;
                    running >= share * total
                })
                .map_or(f64::NAN, |s| s.0)
        };
        let long: f64 = samples.iter().filter(|s| s.0 > 1.2).map(|s| s.1).sum();
        // Tissue round 22: the Gauss points beyond the passive curve's
        // measured range and the passive force they carry, flagged.
        let limit = biomech_arm::passive_range::measured_to(arm).unwrap_or(f64::INFINITY);
        let beyond =
            biomech_arm::passive_range::body_beyond_measured(bodies, 0, case.activation, limit)?;
        writeln!(
            text,
            "TURN {tag} | beyond the measured l {limit}: {:.1} % of the muscle's volume, longest l \
             {:.3}; fibre force at activation {}: active {:.1} N, passive {:.1} N, {:.1} N of it on \
             the extrapolated curve |",
            100.0 * beyond.volume_share(),
            beyond.longest,
            case.activation,
            beyond.active_force,
            beyond.passive_force,
            beyond.passive_force_beyond
        )?;
        if let Some(flag) = beyond.flag(&tag, limit) {
            writeln!(text, "TURN {tag} | {flag} |")?;
        }
        if let Some(last) = samples.last() {
            let (s, nn, w) = frame(&last.3);
            writeln!(
                text,
                "TURN {tag} | fibres cube by cube: normalised length {:.2}, {:.2}, {:.2}, {:.2} (10th, \
                 50th, 90th, 99th percentile by volume); {:.1} % of the volume beyond 1.2; longest \
                 {:.2} with gain {:.3} at ({s:.1}, {nn:.1}, {w:.1}) mm |",
                percentile(0.1),
                percentile(0.5),
                percentile(0.9),
                percentile(0.99),
                100.0 * long / total.max(1e-30),
                last.0,
                last.2,
            )?;
        }
        // The cubes whose fibres are beyond 1.2 of optimal length beside
        // all muscle cubes, in the atlas pose: the angle of their fibres to
        // the line muscle's path where it passes nearest, and their
        // distance from the nearest node bound at the origin.
        let reference = touch.lattice.nodes();
        let atlas = arm.reference_pose();
        let path = arm.model.muscles()[info.line.index]
            .path
            .state(skeleton, &atlas)?;
        let segments: Vec<(Vector3<f64>, Vector3<f64>)> = path
            .points
            .windows(2)
            .filter_map(|pair| match pair {
                [a, b] if (b - a).norm() > 1e-9 => Some((*a, *b)),
                _ => None,
            })
            .collect();
        let describe = |cube: usize| -> Option<(f64, f64)> {
            let cell = touch.lattice.cells().get(cube)?;
            let centre = cell
                .nodes
                .iter()
                .map(|&n| reference[n])
                .sum::<Vector3<f64>>()
                / 8.0;
            let along = segments
                .iter()
                .map(|(a, b)| {
                    let d = b - a;
                    let t = ((centre - a).dot(&d) / d.norm_squared()).clamp(0.0, 1.0);
                    ((a + d * t - centre).norm(), d.normalize())
                })
                .min_by(|p, q| p.0.total_cmp(&q.0))?
                .1;
            let fibre = body.solid.elements()[cube].fibre;
            let angle = fibre.dot(&along).abs().clamp(0.0, 1.0).acos().to_degrees();
            let near = origin
                .iter()
                .map(|&n| (reference[n] - centre).norm())
                .fold(f64::INFINITY, f64::min);
            Some((angle, near))
        };
        let summary = |chosen: &[&(f64, f64, f64, Vector3<f64>, usize)]| {
            let (mut angle, mut near, mut weight) = (0.0, 0.0, 0.0);
            for sample in chosen {
                if let Some((a, d)) = describe(sample.4) {
                    angle += a * sample.1;
                    near += d * sample.1;
                    weight += sample.1;
                }
            }
            (angle / weight.max(1e-30), 1e3 * near / weight.max(1e-30))
        };
        let stretched: Vec<_> = samples.iter().filter(|s| s.0 > 1.2).collect();
        let every: Vec<_> = samples.iter().collect();
        if !stretched.is_empty() {
            let (a1, d1) = summary(&stretched);
            let (a0, d0) = summary(&every);
            writeln!(
                text,
                "TURN {tag} | cubes beyond 1.2: fibres {a1:.1}° to the line path in the atlas \
                 pose and {d1:.1} mm from the nearest bound origin node (all \
                 muscle cubes: {a0:.1}°, {d0:.1} mm), by volume |"
            )?;
        }
    }
    // Station by station.
    let slabs = bodies.slab_account(0, &forces).ok_or("no slab account")?;
    let belly = info.belly_stations.unwrap_or((0, 0));
    for slab in slabs.iter().step_by(3) {
        // The force the cut delivers to the part beyond it balances the
        // external forces on that part.
        let m_cut: f64 = -(0..x.len())
            .filter(|&n| info.station_of_node[n] > slab.station)
            .map(|n| moment(&x[n], &forces.solid[n]))
            .sum::<f64>();
        let pull = -slab.carried_vector;
        let tension = pull.norm();
        let radial = square(slab.centre - on_axis).try_normalize(1e-12);
        let tangential = radial.map(|r| u.cross(&r));
        let (s, nn, w) = frame(&slab.centre);
        writeln!(
            text,
            "TURN {tag} | station {} ({}) | centre ({s:.1}, {nn:.1}, {w:.1}) mm, {:.1} mm from the \
             axis | carried {tension:.1} N | moment of it {m_cut:+.3} N·m, lever {:+.1} mm | its \
             direction against the tangent {:+.2}, against the radius {:+.2} |",
            slab.station,
            if slab.station < belly.0 {
                "origin tendon"
            } else if slab.station > belly.1 {
                "insertion tendon"
            } else {
                "belly"
            },
            1e3 * axis_distance(&slab.centre),
            1e3 * m_cut / tension.max(1e-12),
            tangential.map_or(f64::NAN, |t| pull.dot(&t) / tension.max(1e-12)),
            radial.map_or(f64::NAN, |r| pull.dot(&r) / tension.max(1e-12)),
        )?;
    }
    // Tissue round T30: how the belly's fibres pull along the force their
    // station carries, by thirds of the belly from the origin: muscle
    // volume, mean normalised length, mean stress over peak, mean cosine of
    // the deformed fibres to the carried force, and their product.
    {
        let pulls: Vec<Option<Vector3<f64>>> = (0..info.stations.count())
            .map(|station| {
                slabs
                    .iter()
                    .find(|slab| slab.station == station)
                    .and_then(|slab| slab.carried_vector.try_normalize(1e-12))
            })
            .collect();
        let pull = |station: usize| pulls.get(station).copied().flatten();
        if let Some(profile) = station_profile(bodies, 0, case.activation, &pull) {
            let rows: Vec<_> = profile.iter().filter(|row| row.1 > 0.0).collect();
            let thirds = rows.len().div_ceil(3).max(1);
            let mut parts = Vec::new();
            for (part, chunk) in rows.chunks(thirds).enumerate() {
                let volume: f64 = chunk.iter().map(|row| row.1).sum();
                let mean = |pick: fn(&StationRow) -> f64| {
                    chunk.iter().map(|row| row.1 * pick(row)).sum::<f64>() / volume.max(1e-30)
                };
                parts.push(format!(
                    "part {part} (stations {}–{}): {:.1} cm³, l {:.3}, stress {:.3}, cos {:.3}",
                    chunk.first().map_or(0, |row| row.0),
                    chunk.last().map_or(0, |row| row.0),
                    1e6 * volume,
                    mean(|row| row.2),
                    mean(|row| row.3),
                    mean(|row| row.4),
                ));
            }
            writeln!(text, "TURN {tag} | belly by thirds: {} |", parts.join("; "))?;
        }
    }
    // The bound origin, up the humerus.
    if let (false, Some(e_h)) = (
        origin.is_empty(),
        square(centroid(&origin) - on_axis).try_normalize(1e-12),
    ) {
        let heights: Vec<f64> = origin
            .iter()
            .map(|&n| 1e3 * (x[n] - on_axis).dot(&e_h))
            .collect();
        let nearest = origin
            .iter()
            .map(|&n| 1e3 * axis_distance(&x[n]))
            .fold(f64::INFINITY, f64::min);
        let (s, nn, w) = frame(&centroid(&origin));
        writeln!(
            text,
            "TURN {tag} | bound origin: {} nodes from {:.1} to {:.1} mm up the humerus from the \
             axis (centre {:.1} mm, at ({s:.1}, {nn:.1}, {w:.1}) mm), nearest {nearest:.1} mm from \
             the axis |",
            origin.len(),
            heights.iter().copied().fold(f64::INFINITY, f64::min),
            heights.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            1e3 * (centroid(&origin) - on_axis).dot(&e_h),
        )?;
        // Where along the origin the body pulls on the humerus: the
        // force-weighted height of the bound nodes, and the share of the
        // pull taken by the nodes within 10 mm of the axis's height.
        let pulls: Vec<f64> = origin.iter().map(|&n| solid[n].norm()).collect();
        let total: f64 = pulls.iter().sum();
        let weighted: f64 = pulls.iter().zip(&heights).map(|(f, h)| f * h).sum();
        let low: f64 = pulls
            .iter()
            .zip(&heights)
            .filter(|(_, h)| h.abs() < 10.0)
            .map(|(f, _)| f)
            .sum();
        let resultant: Vector3<f64> = origin.iter().map(|&n| solid[n]).sum();
        writeln!(
            text,
            "TURN {tag} | origin pull: {total:.1} N over its nodes (resultant {:.1} N), centre of \
             pull {:.1} mm up the humerus; {:.0} % of it on the nodes within 10 mm of the axis's \
             height |",
            resultant.norm(),
            weighted / total.max(1e-12),
            100.0 * low / total.max(1e-12)
        )?;
    }
    let path = arm.model.muscles()[info.line.index]
        .path
        .state(skeleton, &q)?;
    let points: Vec<String> = path
        .points
        .iter()
        .map(|p| {
            let (s, nn, w) = frame(p);
            format!("({s:.0}, {nn:.0}, {w:.0})")
        })
        .collect();
    writeln!(
        text,
        "TURN {tag} | line path {} | line moment arm {:+.1} mm |",
        points.join(" "),
        1e3 * path.moment_arms[0]
    )?;
    // Tissue round T30: the line muscle in balance in the same pose at the
    // same activation, for the body's fibres beside it.
    let line = info.line.parameters.equilibrium(path.length, 0.0, case.activation)?;
    writeln!(
        text,
        "TURN {tag} | line in balance: normalised fibre length {:.3}, pennation {:.1}°, tendon \
         strain {:.4}, pull {:.1} N, moment {:+.3} N·m |",
        line.norm_fiber_length,
        line.pennation_angle.to_degrees(),
        line.tendon_strain,
        line.tendon_force,
        line.tendon_force * path.moment_arms[0],
    )?;
    Ok(text)
}

/// How each chosen body turns the elbow ([`turning_report`]): alone on
/// cubes of `TISSUE_SPACING` (8 mm), relaxed and fully active at each of
/// `TISSUE_ANGLES` (12°, 90°, 110°, 130°); with `TISSUE_PICTURES` set, its
/// pictures too, and with `TISSUE_DUMP` set to a directory, each state as
/// JSON (every node's place at rest and now, every cube's fill, region and
/// fibre), for measurements outside the test. Run with
/// `cargo test -p biomech_arm --features parallel --test tissue_muscles -- --ignored --nocapture turns`.
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_how_a_body_turns_the_elbow() -> TestResult {
    // The committed atlas tissue, or the variant's or `TISSUE_PATH`'s
    // surfaces (tissue round 18).
    let tissue = common::variant::tissue()?;
    let chosen = std::env::var("TISSUE_MUSCLES").unwrap_or_else(|_| "brachioradialis".into());
    let names: Vec<&str> = chosen.split(',').map(str::trim).collect();
    let angles = numbers_from_env("TISSUE_ANGLES", &[11.9, 90.0, 110.0, 130.0]);
    let spacing = numbers_from_env("TISSUE_SPACING", &[0.008])[0];
    let activations = numbers_from_env("TISSUE_ACTIVATIONS", &[RESTING, 1.0]);
    let mut outcomes: Vec<Result<String, String>> = Vec::new();
    std::thread::scope(|scope| {
        let running: Vec<_> = names
            .iter()
            .map(|name| {
                let (tissue, angles, activations) = (&tissue, &angles, &activations);
                scope.spawn(move || {
                    let mut text = String::new();
                    let inspect =
                        |arm: &Arm, bodies: &TissueArm, case: &Case, load: &TissueLoad| {
                            match turning_report(arm, bodies, case, load) {
                                Ok(report) => text.push_str(&report),
                                Err(error) => text.push_str(&format!("TURN failed: {error}\n")),
                            }
                            if let Ok(directory) = std::env::var("TISSUE_PICTURES") {
                                let info = &bodies.bodies[0];
                                let pull = load.bodies[0]
                                    .attachments
                                    .iter()
                                    .filter(|entry| Some(entry.link) == info.insertion_link)
                                    .map(|entry| entry.force)
                                    .sum();
                                if let Err(error) = draw_state(arm, bodies, case, pull, &directory)
                                {
                                    text.push_str(&format!("TURN picture failed: {error}\n"));
                                }
                            }
                        };
                    measure(tissue, name, spacing, angles, activations, inspect)
                        .map(|_| text)
                        .map_err(|error| format!("{name}: {error}"))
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
    let mut failures = Vec::new();
    for outcome in outcomes {
        match outcome {
            Ok(text) => print!("{text}"),
            Err(error) => failures.push(error),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

/// How well the smooth surface of [`biomech::tissue::surface_contact`]
/// reads each paired body in the atlas pose: for the surface vertices of
/// body A that lie within half the radius of body B's reconstructed surface
/// (as B's own triangles give the distance), the coherence of B's triangle
/// normals within the radius, `|Σ θ n| / Σ θ` (one on a flat face; near zero
/// where the triangles of two opposite faces of a thin part of B fall within
/// the radius and their normals cancel), and the reconstructed distance
/// beside the exact one. `TISSUE_MUSCLES` chooses the bodies (the three
/// flexors on the front of the upper arm by default), `TISSUE_RADIUS` the
/// radius factor (2), `TISSUE_NEAR` a point (millimetres, `x,y,z`) to
/// describe what lies near it.
#[test]
#[ignore = "a measurement that takes seconds"]
fn measure_how_the_smooth_surfaces_read_each_other() -> TestResult {
    use biomech::tissue::overlap::DeformedSurface;
    use nalgebra::Vector3;
    let tissue = TissueDefinition::atlas()?;
    let chosen = std::env::var("TISSUE_MUSCLES")
        .unwrap_or_else(|_| "biceps_long,biceps_short,brachialis".into());
    let names: Vec<&str> = chosen.split(',').map(str::trim).collect();
    let factor = numbers_from_env("TISSUE_RADIUS", &[2.0])[0];
    let near = numbers_from_env("TISSUE_NEAR", &[]);
    let sided = numbers_from_env("TISSUE_SIDED", &[]).first().copied();
    let meshes = names
        .iter()
        .map(|name| -> Result<_, Box<dyn Error>> {
            Ok(tissue.muscle(name).ok_or("no muscle")?.surface.mesh()?)
        })
        .collect::<Result<Vec<_>, _>>()?;
    println!(
        "| A | B | B's radius | A's points within R/2 of B | coherence below 0.9 | below 0.5 | \
         least coherence: where (mm), exact distance, read distance |"
    );
    println!("|---|---|---|---|---|---|---|");
    for (a, mesh_a) in meshes.iter().enumerate() {
        for (b, mesh_b) in meshes.iter().enumerate() {
            if a == b {
                continue;
            }
            let triangles = mesh_b.triangles();
            let v = mesh_b.vertices();
            let mut centres = Vec::new();
            let mut normals = Vec::new();
            let mut areas = Vec::new();
            for t in triangles {
                let [p, q, r] = t.map(|i| v[i as usize]);
                let m = (q - p).cross(&(r - p));
                centres.push((p + q + r) / 3.0);
                normals.push(m.normalize());
                areas.push(0.5 * m.norm());
            }
            let radius = factor * (areas.iter().sum::<f64>() / areas.len() as f64).sqrt();
            let exact = DeformedSurface::new(v, triangles)?;
            let read = |x: &Vector3<f64>| {
                let (mut sum, mut centre, mut normal) = (0.0, Vector3::zeros(), Vector3::zeros());
                for ((c, n), area) in centres.iter().zip(&normals).zip(&areas) {
                    let q = (x - c).norm_squared() / (radius * radius);
                    if q < 1.0 {
                        // `TISSUE_SIDED` (a fraction δ of the radius): the
                        // triangles more than δ R in front of the point fade
                        // out, gone at 2 δ R.
                        let sided = sided.map_or(1.0, |delta: f64| {
                            let h = (x - c).dot(n) / (delta * radius);
                            let t = (h + 2.0).clamp(0.0, 1.0);
                            t * t * t * (10.0 - 15.0 * t + 6.0 * t * t)
                        });
                        let theta = area * (1.0 - q).powi(3) * sided;
                        sum += theta;
                        centre += c * theta;
                        normal += n * theta;
                    }
                }
                (sum > 0.0).then(|| {
                    let coherence = normal.norm() / sum;
                    let value = (normal / normal.norm()).dot(&(x - centre / sum));
                    (coherence, value)
                })
            };
            let (mut close, mut below9, mut below5) = (0, 0, 0);
            let mut least = (f64::INFINITY, Vector3::zeros(), 0.0, 0.0);
            let mut worst = 0.0_f64;
            for x in mesh_a.vertices() {
                let depth = exact.depth(x);
                let outside = centres
                    .iter()
                    .map(|c| (x - c).norm())
                    .fold(f64::INFINITY, f64::min);
                let distance = if depth > 0.0 { -depth } else { outside };
                if distance.abs() > 0.5 * radius {
                    continue;
                }
                let Some((coherence, value)) = read(x) else {
                    continue;
                };
                close += 1;
                below9 += usize::from(coherence < 0.9);
                below5 += usize::from(coherence < 0.5);
                if coherence < least.0 {
                    least = (coherence, *x, distance, value);
                }
                if distance < 0.0 && distance > -0.25 * radius {
                    worst = worst.max((value - distance).abs());
                }
            }
            println!(
                "| {} | {} | {:.1} mm | {close} | {below9} | {below5} | {:.2}: ({:.1}, {:.1}, \
                 {:.1}), {:+.2} mm, {:+.2} mm | largest error of the read depth of points inside within R/4: {:.2} mm |",
                names[a],
                names[b],
                radius * 1e3,
                least.0,
                least.1.x * 1e3,
                least.1.y * 1e3,
                least.1.z * 1e3,
                least.2 * 1e3,
                least.3 * 1e3,
                worst * 1e3
            );
            if near.len() == 3 {
                let point = Vector3::new(near[0], near[1], near[2]) * 1e-3;
                let depth = exact.depth(&point);
                let nearest = centres
                    .iter()
                    .map(|c| (point - c).norm())
                    .fold(f64::INFINITY, f64::min);
                println!(
                    "near ({:.1}, {:.1}, {:.1}) mm, B = {}: nearest triangle centre {:.2} mm \
                     (inside by {:.2} mm), read {:?}",
                    near[0],
                    near[1],
                    near[2],
                    names[b],
                    nearest * 1e3,
                    depth * 1e3,
                    read(&point).map(|(c, v)| (c, v * 1e3))
                );
            }
        }
    }
    Ok(())
}

/// Whether each body's fibres run along its line muscle (issue I38): for
/// every cube, in the atlas pose, the angle between its fibre direction and
/// the line muscle's path where the path passes nearest the cube's centre,
/// and whether the fibre points from origin toward insertion as the path
/// does (the fibre law reads only `|F a|`, so a reversed direction would
/// change nothing, but a turned one would). Percentiles by tissue volume,
/// for the tendon of origin, the belly, the tendon of insertion and an
/// internal tendon apart. `TISSUE_MUSCLES` chooses the bodies (every one by
/// default), `TISSUE_SPACING` the cubes (8 mm), `TISSUE_FIBRES` the fibres
/// ([`body_settings`]).
#[test]
#[ignore = "a measurement that takes seconds"]
fn measure_fibre_directions_against_the_line_paths() -> TestResult {
    use biomech::tissue::regions::Region;
    use biomech_arm::tissue_arm::MuscleBody;
    use nalgebra::Vector3;
    let tissue = TissueDefinition::atlas()?;
    let chosen = std::env::var("TISSUE_MUSCLES").unwrap_or_default();
    let names: Vec<&str> = if chosen.is_empty() {
        tissue.muscles.iter().map(|m| m.name.as_str()).collect()
    } else {
        chosen.split(',').map(str::trim).collect()
    };
    let spacing = numbers_from_env("TISSUE_SPACING", &[0.008])[0];
    let arm = elbow_arm(&tissue, &names)?;
    let q = arm.reference_pose();
    println!(
        "| muscle | cubes | angle to the line path: 10th, 50th, 90th percentile, largest | volume \
         turned beyond 30°, 45° | volume pointing back along the path |\n|---|---|---|---|---|"
    );
    for name in &names {
        let muscle = tissue.muscle(name).ok_or("no such muscle")?;
        let body = MuscleBody::build(&arm, &tissue, muscle, &body_settings(spacing))?;
        let path = arm.model.muscles()[body.line.index]
            .path
            .state(arm.model.skeleton(), &q)?;
        let segments: Vec<(Vector3<f64>, Vector3<f64>)> = path
            .points
            .windows(2)
            .filter_map(|pair| match pair {
                [a, b] => Some((*a, *b)),
                _ => None,
            })
            .filter(|(a, b)| (b - a).norm() > 1e-9)
            .collect();
        let distance = |centre: &Vector3<f64>, (a, b): &(Vector3<f64>, Vector3<f64>)| {
            let d = b - a;
            let t = ((centre - a).dot(&d) / d.norm_squared()).clamp(0.0, 1.0);
            (a + d * t - centre).norm()
        };
        for region in [
            Region::OriginTendon,
            Region::Muscle,
            Region::InsertionTendon,
            Region::InternalTendon,
        ] {
            let mut rows: Vec<(f64, f64, bool)> = Vec::new();
            for (cell, cube) in body.lattice.cells().iter().enumerate() {
                if body.regions.cells[cell] != region {
                    continue;
                }
                let centre = cube
                    .nodes
                    .iter()
                    .map(|&n| body.lattice.nodes()[n])
                    .sum::<Vector3<f64>>()
                    / 8.0;
                let Some((a, b)) = segments
                    .iter()
                    .min_by(|x, y| distance(&centre, x).total_cmp(&distance(&centre, y)))
                else {
                    continue;
                };
                let along = (b - a).normalize();
                let cosine = body.directions[cell].dot(&along);
                rows.push((
                    cosine.abs().clamp(0.0, 1.0).acos().to_degrees(),
                    cube.fill,
                    cosine < 0.0,
                ));
            }
            if rows.is_empty() {
                continue;
            }
            rows.sort_by(|x, y| x.0.total_cmp(&y.0));
            let total: f64 = rows.iter().map(|r| r.1).sum();
            let percentile = |share: f64| {
                let mut running = 0.0;
                rows.iter()
                    .find(|r| {
                        running += r.1;
                        running >= share * total
                    })
                    .map_or(f64::NAN, |r| r.0)
            };
            let beyond = |angle: f64| {
                100.0
                    * rows
                        .iter()
                        .filter(|r| r.0 > angle)
                        .map(|r| r.1)
                        .sum::<f64>()
                    / total
            };
            let back = 100.0 * rows.iter().filter(|r| r.2).map(|r| r.1).sum::<f64>() / total;
            println!(
                "| {name} ({}) | {} | {:.1}°, {:.1}°, {:.1}°, {:.1}° | {:.1} %, {:.1} % | {back:.1} \
                 % |",
                match region {
                    Region::OriginTendon => "origin tendon",
                    Region::Muscle => "muscle",
                    Region::InsertionTendon => "insertion tendon",
                    Region::InternalTendon => "internal tendon",
                },
                rows.len(),
                percentile(0.1),
                percentile(0.5),
                percentile(0.9),
                rows.last().map_or(f64::NAN, |r| r.0),
                beyond(30.0),
                beyond(45.0)
            );
        }
    }
    Ok(())
}

/// Tissue round T26: the force and stress of each muscle's internal tendon,
/// station by station along the muscle, on cubes of `TISSUE_SPACING` (8 mm).
/// For each muscle with one: where its fibres end (shares of its force:
/// on the internal tendon, elsewhere on the insertion's set, not found),
/// then for every station that holds a cube of the internal tendon its
/// cubes, the tissue they hold, their least filled fraction, its
/// cross-section, the share of the peak force the tendon carries there
/// (`FibreArrangement::internal_force`), and the reference stress with the
/// whole peak force and with that share. Prints only; the assertions are
/// that the share never falls along the muscle and lies in 0 to 1, and is
/// above nothing in every station that holds internal tendon (a tendon law
/// with no force would have no stiffness).
#[test]
#[ignore = "a measurement that takes seconds"]
fn measure_the_internal_tendons_force_by_station() -> TestResult {
    use biomech::tissue::regions::Region;
    use biomech_arm::tissue_arm::MuscleBody;
    let tissue = TissueDefinition::atlas()?;
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let spacing = numbers_from_env("TISSUE_SPACING", &[0.008])[0];
    let arm = elbow_arm(&tissue, &names)?;
    let cube = spacing.powi(3);
    for muscle in tissue
        .muscles
        .iter()
        .filter(|m| m.internal_tendon.is_some())
    {
        let body = MuscleBody::build(&arm, &tissue, muscle, &body_settings(spacing))?;
        let Some(fibres) = &body.fibres else {
            println!("{}: no internal tendon built", muscle.name);
            continue;
        };
        let force = body.line.parameters.max_isometric_force;
        let ends = fibres.fibre_ends;
        println!(
            "\n### {} (peak force {force:.1} N)\n\nfibres end: internal tendon {:.4}, \
             elsewhere {:.4}, not found {:.4}\n",
            muscle.name, ends.internal_tendon, ends.elsewhere, ends.not_found
        );
        for region in [
            Region::OriginTendon,
            Region::Muscle,
            Region::InternalTendon,
            Region::InsertionTendon,
        ] {
            let held: Vec<usize> = (0..body.lattice.cells().len())
                .filter(|&cell| body.regions.cells[cell] == region)
                .map(|cell| body.station_of_cube[cell])
                .collect();
            println!(
                "{region:?}: stations {:?} to {:?}, {} cubes",
                held.iter().min(),
                held.iter().max(),
                held.len()
            );
        }
        println!(
            "\n| station | cubes | tissue (cm³) | least fill | area (mm²) | share of force | \
             stress, whole force (MPa) | tendon's whole area (mm²) | stress, inserted, over the \
             whole area (MPa) |\n|---|---|---|---|---|---|---|---|---|"
        );
        let count = fibres.internal_area.len();
        let mut last = 0.0;
        for station in 0..count {
            let cells: Vec<usize> = (0..body.lattice.cells().len())
                .filter(|&cell| {
                    body.regions.cells[cell] == Region::InternalTendon
                        && body.station_of_cube[cell] == station
                })
                .collect();
            let share = fibres.internal_force[station];
            assert!((0.0..=1.0 + 1e-9).contains(&share), "share {share}");
            assert!(share + 1e-12 >= last, "the share fell at station {station}");
            last = share;
            if cells.is_empty() {
                continue;
            }
            assert!(share > 0.0, "no force at station {station}");
            let tissue_held: f64 = cells.iter().map(|&c| body.lattice.cells()[c].fill).sum();
            let least = cells
                .iter()
                .map(|&c| body.lattice.cells()[c].fill)
                .fold(f64::INFINITY, f64::min);
            let area = fibres.internal_area[station];
            let whole_area = fibres.tendon_area[station];
            println!(
                "| {station} | {} | {:.3} | {least:.2e} | {:.3} | {share:.4} | {:.3} | {:.3} | \
                 {:.3} |",
                cells.len(),
                tissue_held * cube * 1e6,
                area * 1e6,
                force / area * 1e-6,
                whole_area * 1e6,
                force * share / whole_area * 1e-6,
            );
        }
    }
    Ok(())
}

/// Tissue round T26 (task B): the partly filled cubes of every body of the
/// default tissue on cubes of `TISSUE_SPACING` (8 mm): how many cubes are
/// whole and cut, how the cut cubes' filled fractions spread, how many lie
/// below the solid's smallest weight (`DEFAULT_MIN_FILL`, 0.02) and the
/// tissue that weight adds to them, and the cubes of each region below it;
/// then how far the aggregation of the cut cubes reaches and how little the
/// nodes left as unknowns are held ([`support_row`]). Prints only.
#[test]
#[ignore = "a measurement that takes seconds"]
fn measure_the_partly_filled_cubes() -> TestResult {
    use biomech::tissue::regions::Region;
    use biomech::tissue::solid::DEFAULT_MIN_FILL;
    use biomech_arm::tissue_arm::MuscleBody;
    let tissue = TissueDefinition::atlas()?;
    let names: Vec<&str> = tissue.muscles.iter().map(|m| m.name.as_str()).collect();
    let spacing = numbers_from_env("TISSUE_SPACING", &[0.008])[0];
    let arm = elbow_arm(&tissue, &names)?;
    let edges = [
        1e-4,
        1e-3,
        5e-3,
        DEFAULT_MIN_FILL,
        0.05,
        0.1,
        0.25,
        0.5,
        1.0 - 1e-9,
    ];
    println!(
        "| body | cubes | whole | cut | fill <1e-4 | <1e-3 | <5e-3 | <0.02 | <0.05 | <0.1 | <0.25 | \
         <0.5 | <1 | tissue (cm³) | weight added below 0.02 (cm³) | below 0.02: muscle, tendon, \
         internal tendon |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"
    );
    let mut all = vec![0usize; edges.len()];
    let (mut cubes, mut whole, mut held, mut added) = (0usize, 0usize, 0.0, 0.0);
    let mut support_rows = Vec::new();
    for muscle in &tissue.muscles {
        let body = MuscleBody::build(&arm, &tissue, muscle, &body_settings(spacing))?;
        let bound: Vec<usize> = body.attachments.iter().map(|a| a.node).collect();
        support_rows.push(support_row(
            &muscle.name,
            &body.lattice,
            &bound,
            DEFAULT_MIN_FILL,
        )?);
        let fills: Vec<f64> = body.lattice.cells().iter().map(|c| c.fill).collect();
        let mut bins = vec![0usize; edges.len()];
        for &fill in &fills {
            if let Some(bin) = edges.iter().position(|&edge| fill < edge) {
                bins[bin] += 1;
            }
        }
        let full = fills.iter().filter(|&&f| f >= 1.0 - 1e-9).count();
        let volume = body.lattice.spacing().powi(3);
        let tissue_held: f64 = fills.iter().sum::<f64>() * volume;
        let weight_added: f64 = fills
            .iter()
            .map(|&f| (DEFAULT_MIN_FILL - f).max(0.0))
            .sum::<f64>()
            * volume;
        let mut by_region = [0usize; 3];
        for (fill, region) in fills.iter().zip(&body.regions.cells) {
            if *fill < DEFAULT_MIN_FILL {
                let slot = match region {
                    Region::Muscle => 0,
                    Region::InternalTendon => 2,
                    _ => 1,
                };
                by_region[slot] += 1;
            }
        }
        println!(
            "| {} | {} | {full} | {} | {} | {:.2} | {:.3} | {}, {}, {} |",
            muscle.name,
            fills.len(),
            fills.len() - full,
            bins.iter()
                .map(|b| b.to_string())
                .collect::<Vec<_>>()
                .join(" | "),
            tissue_held * 1e6,
            weight_added * 1e6,
            by_region[0],
            by_region[1],
            by_region[2],
        );
        for (total, bin) in all.iter_mut().zip(&bins) {
            *total += bin;
        }
        cubes += fills.len();
        whole += full;
        held += tissue_held;
        added += weight_added;
    }
    println!(
        "| all | {cubes} | {whole} | {} | {} | {:.2} | {:.3} | |",
        cubes - whole,
        all.iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(" | "),
        held * 1e6,
        added * 1e6
    );
    println!(
        "\n| body | interior cubes | unreached cubes | unreached below 0.02 | tied nodes | free \
         outer nodes | free nodes with support < 0.01 | < 0.0025 | least support (floored) | \
         least support (unfloored) | free nodes the floor raises 2× or more |\n\
         |---|---|---|---|---|---|---|---|---|---|---|"
    );
    for row in &support_rows {
        println!("{row}");
    }
    Ok(())
}

/// One row of [`measure_the_partly_filled_cubes`]' second table: how far
/// the aggregation of the cut cubes ([`Aggregation`], as the arm builds it:
/// the attachment nodes independent) reaches, and the *support* of each
/// node that is still an unknown (neither tied nor bound): the weights
/// of the cubes that hold it over eight, so one for a node inside whole
/// cubes. A node's share of the stiffness's diagonal scales with its
/// support, so the least support bounds how small the matrix's smallest
/// eigenvalues get relative to the rest (de Prenter et al. 2017,
/// `de-prenter-2017`).
fn support_row(
    name: &str,
    lattice: &biomech::tissue::lattice::Lattice,
    bound: &[usize],
    min_fill: f64,
) -> Result<String, Box<dyn Error>> {
    use biomech::tissue::extension::Aggregation;
    let aggregation = Aggregation::of(lattice, bound)?;
    let cells = lattice.cells();
    let unreached_low = cells
        .iter()
        .zip(&aggregation.roots)
        .filter(|(cell, root)| root.is_none() && cell.fill < min_fill)
        .count();
    let mut floored = vec![0.0; lattice.nodes().len()];
    let mut raw = vec![0.0; lattice.nodes().len()];
    for cell in cells {
        for &node in &cell.nodes {
            floored[node] += cell.fill.max(min_fill) / 8.0;
            raw[node] += cell.fill / 8.0;
        }
    }
    let mut fixed = vec![false; floored.len()];
    for tied in aggregation.extension.tied() {
        fixed[tied.node] = true;
    }
    for &node in bound {
        fixed[node] = true;
    }
    let free: Vec<usize> = (0..floored.len())
        .filter(|&node| !fixed[node] && floored[node] > 0.0)
        .collect();
    let below = |limit: f64| free.iter().filter(|&&n| floored[n] < limit).count();
    let least = |values: &[f64]| {
        free.iter()
            .map(|&n| values[n])
            .fold(f64::INFINITY, f64::min)
    };
    let raised = free.iter().filter(|&&n| floored[n] >= 2.0 * raw[n]).count();
    Ok(format!(
        "| {name} | {} | {} | {unreached_low} | {} | {} | {} | {} | {:.2e} | {:.2e} | {raised} |",
        aggregation.interior_count(),
        aggregation.unreached_count(),
        aggregation.extension.tied().len(),
        aggregation.free_outer.len(),
        below(0.01),
        below(0.0025),
        least(&floored),
        least(&raw),
    ))
}

/// Pennation and shape under contraction, against the measurements of
/// R10b stage 4 (tissue round 10): each muscle alone on 8 mm cubes at the
/// elbow angles `TISSUE_ANGLES` (11.9° and 90° by default) and the
/// activations `TISSUE_ACTIVATIONS` (relaxed, 0.3 and 1 by default). For
/// each state: the mean angle of the fibres to the muscle's line and to the
/// direction of the tendon in the same cube ([`TissueArm::cube_deformation`]),
/// the thickness of the middle 40 % of the belly forward and its width
/// across, and the deformation of the cubes. Herbert & Gandevia 1995
/// (`herbert1995`, read in full): brachialis 9.0 ± 2.0° relaxed over
/// all elbow angles (a small change with the angle could not be resolved,
/// `thom2017`), 22–30° (24.7 ± 2.4°) fully active at 90°. The biceps
/// test is the owner's of 2026-11-17 (R14b section 1.2, read from
/// `zhong2008`): on contraction the long head thickens at least four times
/// as much as it widens, with its width changing by −20 % to +5 %; Akagi et
/// al. 2011's narrowing (`akagi2011`, read in full by R14b) is of the flexor
/// group lying supine, measured in `tests/transverse_shape.rs` (tissue
/// round 11). `TISSUE_MUSCLES` chooses the muscles (brachialis and the
/// long head of biceps by default).
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_pennation_and_shape_under_contraction() -> TestResult {
    use biomech_arm::tissue_arm::CubeDeformation;
    use nalgebra::Vector3;
    type Row = (
        f64,
        f64,
        Option<CubeDeformation>,
        Option<f64>,
        Option<f64>,
        f64,
    );
    let tissue = TissueDefinition::atlas()?;
    let chosen =
        std::env::var("TISSUE_MUSCLES").unwrap_or_else(|_| "brachialis,biceps_long".into());
    let names: Vec<&str> = chosen.split(',').map(str::trim).collect();
    let angles = numbers_from_env("TISSUE_ANGLES", &[11.9, 90.0]);
    let activations = numbers_from_env("TISSUE_ACTIVATIONS", &[RESTING, 0.3, 1.0]);
    let mut outcomes: Vec<Result<Vec<Row>, String>> = Vec::new();
    std::thread::scope(|scope| {
        let running: Vec<_> = names
            .iter()
            .map(|name| {
                let (tissue, angles, activations) = (&tissue, &angles, &activations);
                scope.spawn(move || {
                    let mut rows = Vec::new();
                    let inspect = |_: &Arm, bodies: &TissueArm, case: &Case, _: &TissueLoad| {
                        rows.push((
                            case.angle,
                            case.activation,
                            bodies.cube_deformation(0),
                            bodies.thickness(0, &Vector3::x(), (0.3, 0.7)),
                            bodies.thickness(0, &Vector3::z(), (0.3, 0.7)),
                            case.body_force,
                        ));
                    };
                    let spacing = numbers_from_env("TISSUE_SPACING", &[0.008])[0];
                    measure(tissue, name, spacing, angles, activations, inspect)
                        .map(|_| rows)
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
    println!(
        "| muscle | elbow | activation | pull | fibre angle to the muscle's line: reference, now | \
         to the tendon's direction: reference, now | thickness forward | width across | cubes \
         inverted, nearly inverted, distorted | distortion: 99th percentile, largest |\n\
         |---|---|---|---|---|---|---|---|---|---|"
    );
    for (name, outcome) in names.iter().zip(&outcomes) {
        match outcome {
            Ok(rows) => {
                for (angle, activation, deformation, thick, wide, pull) in rows {
                    let Some(m) = deformation else { continue };
                    println!(
                        "| {name} | {angle:.1}° | {activation:.2} | {pull:.1} N | {:.1}°, {:.1}° | \
                         {:.1}°, {:.1}° | {:.1} mm | {:.1} mm | {}, {}, {} | {:.2}, {:.2} |",
                        m.fibre_angle_reference.to_degrees(),
                        m.fibre_angle_now.to_degrees(),
                        m.tendon_angle_reference.to_degrees(),
                        m.tendon_angle_now.to_degrees(),
                        thick.unwrap_or(f64::NAN) * 1e3,
                        wide.unwrap_or(f64::NAN) * 1e3,
                        m.inverted,
                        m.near_inverted,
                        m.distorted,
                        m.distortion[1],
                        m.distortion[2],
                    );
                }
            }
            Err(error) => println!("| {name} | failed: {error} |"),
        }
    }
    Ok(())
}

/// One time step of every body of `bodies` from elbow angle `from.0` and
/// activations `from.1` to `to` (degrees; one activation per body), in two
/// halves, each again if need be, when the tissue's search fails (as
/// [`advance`] for one body).
/// Whether round F1's diagnostic traces the solver now
/// (`measure_the_heads_together`).
static STALL_TRACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Round F1's diagnostic: for each body, the three nodes nearest `point` in
/// the present shape, with the forces on each by source and the cubes
/// around each (grid index, fill, weight, region, station).
fn probe_nodes(
    bodies: &TissueArm,
    skeleton: &Multibody,
    angle: f64,
    activations: &[f64],
    point: &nalgebra::Vector3<f64>,
) -> Result<(), Box<dyn Error>> {
    let q = elbow(angle);
    let forces = bodies
        .tissue
        .node_forces(skeleton, &q, &bodies.activations(activations))?;
    for (index, info) in bodies.bodies.iter().enumerate() {
        let Some(body) = bodies.tissue.body(index) else {
            continue;
        };
        let x = bodies.tissue.positions(index);
        let mut near: Vec<usize> = (0..x.len()).collect();
        near.sort_by(|a, b| (x[*a] - point).norm().total_cmp(&(x[*b] - point).norm()));
        let parts = &forces[index];
        for &node in near.iter().take(3) {
            let distance = (x[node] - point).norm();
            if distance > 0.012 {
                continue;
            }
            let obstacles: Vec<String> = parts
                .obstacles
                .iter()
                .enumerate()
                .filter(|(_, f)| f[node].norm() > 1e-3)
                .map(|(o, f)| {
                    format!(
                        "{} {:.2} N",
                        bodies.obstacles.get(o).map_or("?", String::as_str),
                        f[node].norm()
                    )
                })
                .collect();
            println!(
                "PROBE {} node {node}, {:.2} mm away{}: material {:.2} N, bodies {:.2} N, ties {:.2} N, \
                 weight {:.3} N, bone [{}]",
                info.name,
                distance * 1e3,
                if parts.bound[node] { " (bound)" } else { "" },
                parts.solid[node].norm(),
                parts.bodies[node].norm(),
                parts.ties[node].norm(),
                parts.weight[node].norm(),
                obstacles.join(", ")
            );
            let solid = &body.solid;
            for (element, made) in solid.elements().iter().enumerate() {
                if !made.nodes.contains(&node) {
                    continue;
                }
                let cell = body
                    .touch
                    .as_ref()
                    .and_then(|t| t.lattice.cells().get(element));
                println!(
                    "PROBE   cube {element} {:?}: fill {:.3e}, weight {:.3e}, {:?}, station {}",
                    cell.map(|c| c.index),
                    made.fill,
                    solid.weight(element),
                    info.regions.get(element),
                    info.station_of_cube
                        .get(element)
                        .copied()
                        .unwrap_or(usize::MAX)
                );
            }
        }
    }
    Ok(())
}

fn advance_together(
    bodies: &mut TissueArm,
    skeleton: &Multibody,
    from: (f64, &[f64]),
    to: (f64, &[f64]),
    time_step: f64,
    halvings_left: usize,
) -> Result<TissueLoad, CoupledError> {
    let outcome = bodies
        .tissue
        .step(skeleton, &elbow(to.0), &bodies.activations(to.1), time_step);
    match outcome {
        Err(CoupledError::NotConverged { .. }) if halvings_left > 0 => {
            let middle: Vec<f64> = from
                .1
                .iter()
                .zip(to.1)
                .map(|(a, b)| 0.5 * (a + b))
                .collect();
            let half = 0.5 * time_step;
            let angle = 0.5 * (from.0 + to.0);
            advance_together(
                bodies,
                skeleton,
                from,
                (angle, &middle),
                half,
                halvings_left - 1,
            )?;
            advance_together(
                bodies,
                skeleton,
                (angle, &middle),
                to,
                half,
                halvings_left - 1,
            )
        }
        other => other,
    }
}

/// Tissue round 18: the flexors at the front of the elbow together, to find
/// which body or pair loses the volume curl's moment (tissue round 17,
/// section 5). The bodies of `TISSUE_MUSCLES` (by default both heads of
/// biceps, brachialis, brachioradialis, pronator teres and ECRL) on the
/// surfaces `TISSUE_PATH` names (or the variant's), on 8 mm cubes, kept out
/// of the bones and of each neighbouring body (`TISSUE_PAIRS=none` leaves
/// them free of each other; `TISSUE_DROP=a+b,c+d` leaves those pairs
/// free), are turned at rest from the atlas pose to `TISSUE_ANGLES`' first
/// angle (80°), raised to their activations and left to settle. The
/// activations are `TISSUE_ACTIVATIONS` (one per body), or else the
/// committed atlas curl's (`models/arm/recordings/elbow-curl.kenrun`) at the
/// first frame at or past the angle, times `TISSUE_SCALE` (1). Printed per
/// body: its pull on its insertion and the elbow moment of its bindings and
/// of its contact with the bones (each body's own link forces through the
/// skeleton's Jacobian, so that they add up to the tissue's joint force),
/// the lever of its pull, the moment about the elbow's axis of the other
/// bodies' pressure on it, and its line muscle in the same state; then each
/// pair's contact force and depth. Run with
/// `cargo measure -p biomech_arm --test tissue_muscles -- --ignored --nocapture together`.
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_the_flexors_together_at_the_front_of_the_elbow() -> TestResult {
    use biomech_arm::tissue_arm::MuscleContact;
    use biomech_arm::tissue_recording::Recording;
    use nalgebra::{Vector3, Vector6};
    let tissue = common::variant::tissue()?;
    let chosen = std::env::var("TISSUE_MUSCLES").unwrap_or_else(|_| {
        "biceps_long,biceps_short,brachialis,brachioradialis,pronator_teres,\
         extensor_carpi_radialis_longus"
            .into()
    });
    let names: Vec<&str> = chosen.split(',').map(str::trim).collect();
    let angle = numbers_from_env("TISSUE_ANGLES", &[80.0])[0];
    let scale = numbers_from_env("TISSUE_SCALE", &[1.0])[0];
    let activations: Vec<f64> = match std::env::var("TISSUE_ACTIVATIONS") {
        Ok(_) => numbers_from_env("TISSUE_ACTIVATIONS", &[]),
        Err(_) => {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../models/arm/recordings/elbow-curl.kenrun");
            let recording = Recording::from_bytes(&std::fs::read(&path)?)?;
            let frame = recording
                .frames
                .iter()
                .find(|f| f.q.first().is_some_and(|q| q.to_degrees() >= angle))
                .ok_or("the recording never reaches the angle")?;
            println!(
                "activations of the recorded atlas curl at t {:.3} s, elbow {:.1}° (times {scale})",
                frame.time,
                frame.q[0].to_degrees()
            );
            names
                .iter()
                .map(|name| {
                    recording
                        .header
                        .bodies
                        .iter()
                        .position(|b| b.name == *name)
                        .map(|i| frame.activations[i])
                        .ok_or_else(|| format!("{name} is not in the recording"))
                })
                .collect::<Result<_, _>>()?
        }
    }
    .iter()
    .map(|a| (a * scale).clamp(RESTING, 1.0))
    .collect();
    if activations.len() != names.len() {
        return Err("TISSUE_ACTIVATIONS needs one activation per body".into());
    }
    let dropped: Vec<(String, String)> = std::env::var("TISSUE_DROP")
        .unwrap_or_default()
        .split(',')
        .filter_map(|pair| {
            let (a, b) = pair.split_once('+')?;
            Some((a.trim().to_string(), b.trim().to_string()))
        })
        .collect();
    let mut kept: Vec<(&str, &str)> = Vec::new();
    for (i, a) in names.iter().enumerate() {
        for b in &names[i + 1..] {
            let gone = dropped
                .iter()
                .any(|(x, y)| (x == a && y == b) || (x == b && y == a));
            if !gone {
                kept.push((a, b));
            }
        }
    }
    let muscles = match std::env::var("TISSUE_PAIRS").as_deref() {
        Ok("none") => MuscleContact::None,
        _ if dropped.is_empty() => MuscleContact::Near,
        _ => MuscleContact::Between(&kept),
    };
    let arm = elbow_arm(&tissue, &names)?;
    let skeleton = arm.model.skeleton();
    let started = Instant::now();
    let mut bodies = TissueArm::build(
        &arm,
        &tissue,
        &names,
        &Contact {
            bones: true,
            muscles,
        },
        &body_settings(0.008),
        &SolveSettings::default(),
    )?;
    let pair_names: Vec<String> = bodies
        .pairs
        .iter()
        .map(|&(a, b)| format!("{}–{}", bodies.bodies[a].name, bodies.bodies[b].name))
        .collect();
    println!(
        "{} bodies, pairs kept apart: {}; activations {:?}; built in {:.1} s",
        names.len(),
        if pair_names.is_empty() {
            "none".into()
        } else {
            pair_names.join(", ")
        },
        activations,
        started.elapsed().as_secs_f64()
    );
    let resting = vec![RESTING; names.len()];
    let mut now = arm.reference_pose()[0].to_degrees();
    let (in_bone, in_body, _) = bodies.start(skeleton, &elbow(now), &resting)?;
    println!(
        "overlap at the start: {:.2} mm with bone, {:.2} mm between paired bodies",
        in_bone * 1e3,
        in_body * 1e3
    );
    let turns = ((angle - now).abs().ceil() as usize).max(1);
    let from = now;
    for turn in 1..=turns {
        let next = from + (angle - from) * turn as f64 / turns as f64;
        advance_together(
            &mut bodies,
            skeleton,
            (now, &resting),
            (next, &resting),
            0.01,
            3,
        )
        .map_err(|error| format!("turning to {next:.1}°: {error}"))?;
        now = next;
        if turn % 10 == 0 {
            println!(
                "turned to {now:.1}° at {:.0} s",
                started.elapsed().as_secs_f64()
            );
        }
    }
    let largest = activations
        .iter()
        .map(|a| (a - RESTING).abs())
        .fold(0.0, f64::max);
    let ramps = ((largest / ACTIVATION_STEP).ceil() as usize).max(1);
    let mut current = resting.clone();
    for ramp in 1..=ramps {
        let next: Vec<f64> = resting
            .iter()
            .zip(&activations)
            .map(|(r, a)| r + (a - r) * ramp as f64 / ramps as f64)
            .collect();
        advance_together(
            &mut bodies,
            skeleton,
            (now, &current),
            (now, &next),
            0.01,
            3,
        )
        .map_err(|error| format!("raising the activations ({ramp} of {ramps}): {error}"))?;
        current = next;
    }
    let mut load = None;
    let mut drift = f64::INFINITY;
    let mut previous = f64::NAN;
    for _ in 0..20 {
        let found = advance_together(
            &mut bodies,
            skeleton,
            (now, &current),
            (now, &current),
            0.05,
            3,
        )
        .map_err(|error| format!("held at {now:.1}°: {error}"))?;
        let total = found.joint_forces[0];
        drift = (total - previous).abs() / total.abs().max(1e-9);
        previous = total;
        load = Some(found);
        if drift < 1e-3 {
            break;
        }
    }
    let load = load.ok_or("no step")?;
    let q = elbow(now);
    let kinematics = skeleton.kinematics(&q)?;
    let (on_axis, u) = elbow_axis(&arm, &q)?;
    let spatial = |link: usize, force: &Vector3<f64>, moment: &Vector3<f64>| {
        kinematics.rotation(link).map(|r| {
            let to_link = r.transpose();
            let (m, f) = (to_link * moment, to_link * force);
            Vector6::new(m.x, m.y, m.z, f.x, f.y, f.z)
        })
    };
    let pressure = bodies
        .tissue
        .node_forces(skeleton, &q, &bodies.activations(&current))?;
    println!(
        "elbow {now:.1}°: tissue joint force {:+.2} N·m (contact with bone {:+.2}); drift in the \
         last step {drift:.1e}; deepest in bone {:.2} mm, in a paired body {:.2} mm; {:.0} s",
        load.joint_forces[0],
        load.contact_joint_forces[0],
        load.deepest_in_obstacle * 1e3,
        load.deepest_in_body * 1e3,
        started.elapsed().as_secs_f64()
    );
    println!(
        "| body | activation | pull on its insertion | moment: bindings | moment: contact with bone \
         | moment: both | lever of the pull (bindings) | moment of the other bodies' pressure on \
         it about the axis | line pull | line moment | line moment arm | moment body ÷ line |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|");
    let (mut sum_body, mut sum_line) = (0.0, 0.0);
    for (index, info) in bodies.bodies.iter().enumerate() {
        let entry = &load.bodies[index];
        let mut bound = vec![Vector6::zeros(); skeleton.link_count()];
        let mut touching = vec![Vector6::zeros(); skeleton.link_count()];
        for a in &entry.attachments {
            bound[a.link] += spatial(a.link, &a.force, &a.moment)?;
        }
        for o in &entry.obstacles {
            let link = bodies.tissue.obstacles()[o.obstacle].link;
            touching[link] += spatial(link, &o.force, &o.moment)?;
        }
        let m_bound = skeleton.generalized_force(&q, &bound)?[0];
        let m_touch = skeleton.generalized_force(&q, &touching)?[0];
        let pull: f64 = entry
            .attachments
            .iter()
            .filter(|a| Some(a.link) == info.insertion_link)
            .map(|a| a.force.norm())
            .sum();
        let x = bodies.tissue.positions(index);
        let m_pressed: f64 = pressure[index]
            .bodies
            .iter()
            .zip(x)
            .map(|(f, p)| (p - on_axis).cross(f).dot(&u))
            .sum();
        let path = &arm.model.muscles()[info.line.index].path;
        let state = path.state(skeleton, &q)?;
        let hill = info
            .line
            .parameters
            .equilibrium(state.length, 0.0, current[index])?;
        let line_moment = state.moment_arms[0] * hill.tendon_force;
        sum_body += m_bound + m_touch;
        sum_line += line_moment;
        println!(
            "| {} | {:.3} | {:.1} N | {:+.2} N·m | {:+.2} N·m | {:+.2} N·m | {:.1} mm | {:+.2} N·m \
             | {:.1} N | {:+.2} N·m | {:.1} mm | {:.3} |",
            info.name,
            current[index],
            pull,
            m_bound,
            m_touch,
            m_bound + m_touch,
            1e3 * m_bound / pull.max(1e-9),
            m_pressed,
            hill.tendon_force,
            line_moment,
            1e3 * state.moment_arms[0],
            (m_bound + m_touch) / line_moment,
        );
        for tie in &entry.ties {
            println!(
                "| {} | tied into {}: {:.1} N, largest separation {:.2} mm |",
                info.name,
                bodies.bodies[tie.into].name,
                tie.force.norm(),
                tie.largest_separation * 1e3
            );
        }
    }
    println!(
        "| all | | | | | {sum_body:+.2} N·m (tissue joint force {:+.2}) | | | | {sum_line:+.2} N·m \
         | | {:.3} |",
        load.joint_forces[0],
        sum_body / sum_line
    );
    println!(
        "| pair | force of the first on the second | of the second on the first | deepest | \
         points touching |"
    );
    println!("|---|---|---|---|---|");
    for &(a, b) in &bodies.pairs {
        let find = |from: usize, to: usize| {
            load.bodies[from]
                .bodies
                .iter()
                .find(|r| r.other == to)
                .copied()
        };
        let (ab, ba) = (find(a, b), find(b, a));
        println!(
            "| {}–{} | {} | {} | {:.2} mm | {} |",
            bodies.bodies[a].name,
            bodies.bodies[b].name,
            ab.map_or("—".into(), |r| format!("{:.1} N", r.force.norm())),
            ba.map_or("—".into(), |r| format!("{:.1} N", r.force.norm())),
            1e3 * ab
                .map_or(0.0, |r| r.deepest)
                .max(ba.map_or(0.0, |r| r.deepest)),
            ab.map_or(0, |r| r.touching) + ba.map_or(0, |r| r.touching),
        );
    }
    Ok(())
}
