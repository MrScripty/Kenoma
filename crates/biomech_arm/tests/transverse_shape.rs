//! How the elbow flexors change shape across their fibres, measured as the
//! experiments measured it (tissue round 11, R14b section 7, rank 1;
//! report `docs/plans/accurate-arm-baseline/reports/tissue-round11-transverse.md`).
//!
//! The measurement is the ignored test. Run it optimised with several
//! threads, for the committed model or a variant (`KENOMA_VARIANT`):
//!
//! ```text
//! cargo test --profile measure --features biomech/parallel -p biomech_arm \
//!     --test transverse_shape -- --ignored --nocapture
//! ```
//!
//! The four bodies of the flexor group of `akagi2011` (both heads of biceps,
//! brachialis and brachioradialis) are built together on 8 mm cubes, kept
//! out of the bones and of each other, with only the elbow free. Lying
//! supine, as Akagi's subjects lay in the scanner, they carry their own
//! weight toward the back of the arm (`TRANSVERSE_GRAVITY=supine`, the
//! default; `off` leaves them weightless; `arm` gives them the arm's own
//! gravity). The elbow is turned from the atlas pose to 80° relaxed, all
//! four are raised to 0.3 and then to full activation, relaxed, and the
//! elbow turned to 90° and the four raised to full activation again.
//!
//! In each state it prints:
//!
//! - **The group's outline** at Akagi's six sites, 0 to 5 cm distal to 60 %
//!   of the upper arm's length (`akagi2011`, read in full: from the acromion
//!   to the lateral epicondyle; here from the top of the humeral head, the
//!   atlas having no acromion among the bones kept, to the lateral
//!   epicondyle, the humerus's most lateral point in its last fifth): the
//!   section of the four deformed surfaces by the plane square to the
//!   humerus's axis; thickness from the top of the flexors to the top of the
//!   humerus, forward; width from side to side; and the cross-section
//!   (each body's section area, summed).
//! - **Brachialis pennation as the ultrasound measures it** (`herbert1995`:
//!   sagittal images through the belly): the mean angle, by tissue, between
//!   the humerus's axis and the fibres of the brachialis cubes of the middle
//!   40 % of its belly that lie within a cube of the sagittal plane through
//!   the belly's centre, each fibre projected into that plane; with the
//!   same over the whole middle belly, unprojected.
//! - **The biceps' and brachialis's thickness and width** at mid-belly
//!   (the middle 40 % of each belly's stations, forward and across) and
//!   the owner's test for the long head of biceps (2026-11-17, from R14b
//!   section 1.2): on contraction it must thicken at least four times as
//!   much as it widens, with its width changing by between −20 % and +5 %.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use biomech::model::Tendon;
use biomech::multibody::Multibody;
use biomech::tissue::coupled::{CoupledError, TissueLoad};
use biomech_arm::tissue_arm::{line_definition, BodySettings, Contact, SolveSettings, TissueArm};
use biomech_arm::tissue_mass::{give_mass, TissueMass};
use biomech_arm::Arm;
use common::shape::{frame, mean_fibre_angle, pennation, section, Frame};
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

/// The flexor group whose outline `akagi2011` measured together.
const GROUP: [&str; 4] = [
    "biceps_long",
    "biceps_short",
    "brachialis",
    "brachioradialis",
];

/// The lowest activation (as in `tissue_muscles.rs`).
const RESTING: f64 = 0.02;

/// Largest change of activation in one time step.
const ACTIVATION_STEP: f64 = 0.025;

/// Standard gravity, m/s².
const GRAVITY: f64 = 9.81;

/// Akagi's sites: distances distal to 60 % of the upper arm's length, m.
const SITES: [f64; 6] = [0.0, 0.01, 0.02, 0.03, 0.04, 0.05];

/// The measured group outline (`akagi2011`, Fig. 3, read by eye ± 0.1 cm;
/// R14b section 1.2): thickness and width at rest and at 30 % MVC, cm, and
/// the cross-section, cm², at each site of [`SITES`].
const AKAGI_THICKNESS: [[f64; 6]; 2] = [
    [3.00, 3.00, 3.15, 3.28, 3.38, 3.45],
    [4.03, 4.22, 4.40, 4.63, 4.73, 4.77],
];
const AKAGI_WIDTH: [[f64; 6]; 2] = [
    [7.00, 7.15, 7.10, 6.95, 6.82, 6.62],
    [6.37, 6.33, 6.07, 5.80, 5.52, 5.25],
];
const AKAGI_AREA: [[f64; 6]; 2] = [
    [18.7, 19.2, 19.8, 20.4, 20.8, 20.9],
    [20.0, 20.9, 21.6, 21.9, 21.7, 20.8],
];

/// The group's outline at each site: thickness, width (m) and area (m²).
fn outline(frame: &Frame, bodies: &TissueArm) -> Vec<(f64, f64, f64)> {
    SITES
        .iter()
        .map(|distal| {
            let level = frame.top + 0.6 * frame.length + distal;
            let (mut forward, mut low, mut high, mut area) =
                (f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY, 0.0);
            for (index, info) in bodies.bodies.iter().enumerate() {
                let positions = bodies.tissue.surface_positions(index);
                let (points, part) = section(frame, &positions, &info.triangles, level);
                area += part;
                for (u, v) in points {
                    forward = forward.max(u);
                    low = low.min(v);
                    high = high.max(v);
                }
            }
            let (bone, _) = section(frame, &frame.humerus.0, &frame.humerus.1, level);
            let bone_top = bone.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
            (forward - bone_top, high - low, area)
        })
        .collect()
}

/// The relaxed state the contraction is compared with: the biceps' and
/// brachialis's thickness and width, and the group's outline at the sites.
type Relaxed = ((f64, f64), (f64, f64), Vec<(f64, f64, f64)>);

fn elbow(degrees: f64) -> DVector<f64> {
    DVector::from_element(1, degrees.to_radians())
}

/// One time step to elbow angle and activation `to`, in halves when the
/// search fails; the load and the iterations it took.
fn advance(
    bodies: &mut TissueArm,
    skeleton: &Multibody,
    from: (f64, f64),
    to: (f64, f64),
    time_step: f64,
    halvings_left: usize,
) -> Result<(TissueLoad, usize), CoupledError> {
    let activations = vec![vec![to.1]; bodies.bodies.len()];
    match bodies
        .tissue
        .step(skeleton, &elbow(to.0), &activations, time_step)
    {
        Err(CoupledError::NotConverged { .. }) if halvings_left > 0 => {
            let middle = (0.5 * (from.0 + to.0), 0.5 * (from.1 + to.1));
            let (_, a) = advance(
                bodies,
                skeleton,
                from,
                middle,
                0.5 * time_step,
                halvings_left - 1,
            )?;
            let (load, b) = advance(
                bodies,
                skeleton,
                middle,
                to,
                0.5 * time_step,
                halvings_left - 1,
            )?;
            Ok((load, a + b))
        }
        other => other.map(|load| {
            let iterations = load
                .bodies
                .iter()
                .map(|b| b.solve.iterations)
                .max()
                .unwrap_or(0);
            (load, iterations)
        }),
    }
}

fn insertion_pull(bodies: &TissueArm, index: usize, load: &TissueLoad) -> f64 {
    let link = bodies.bodies[index].insertion_link;
    load.bodies[index]
        .attachments
        .iter()
        .filter(|entry| Some(entry.link) == link)
        .map(|entry| entry.force.norm())
        .sum()
}

#[test]
#[ignore = "a measurement that takes tens of minutes"]
fn measure_the_flexor_group_as_the_experiments_did() -> TestResult {
    let tissue = common::variant::tissue()?;
    let definition = common::variant::arm_definition()?;
    let definition = line_definition(&definition, &tissue, &GROUP)?.holding(&HELD);
    let arm = Arm::assemble(definition, Tendon::Stretchy)?;
    let skeleton = arm.model.skeleton().clone();
    let spacing = std::env::var("TISSUE_SPACING")
        .ok()
        .and_then(|t| t.parse().ok())
        .unwrap_or(0.008);
    let mut bodies = TissueArm::build(
        &arm,
        &tissue,
        &GROUP,
        &Contact::all(),
        &BodySettings::with_spacing(spacing),
        &SolveSettings::default(),
    )?;
    bodies.tissue.path = common::solver::tissue_path()?;
    let frame = frame(&arm, &tissue, &bodies)?;
    let gravity = std::env::var("TRANSVERSE_GRAVITY").unwrap_or_else(|_| "supine".into());
    if gravity != "off" {
        give_mass(
            &arm,
            &mut bodies,
            &skeleton,
            &TissueMass {
                gravity: true,
                inertia: None,
            },
        )?;
        if gravity == "supine" {
            bodies.tissue.dynamics.gravity = Some(-frame.anterior * GRAVITY);
        }
    }
    println!(
        "model: {}; gravity {gravity}; {} pairs kept apart; upper arm {:.1} mm (head top to \
         lateral epicondyle); sites {:.1}–{:.1} mm below the head's top",
        common::variant::name(),
        bodies.pairs.len(),
        frame.length * 1e3,
        (0.6 * frame.length) * 1e3,
        (0.6 * frame.length + 0.05) * 1e3
    );
    for (index, info) in bodies.bodies.iter().enumerate() {
        let sheet: String = bodies
            .tissue
            .sheets(index)
            .iter()
            .map(|s| {
                format!(
                    "; sheet of {} triangles, {:.1} cm²",
                    s.triangles.len(),
                    s.area() * 1e4
                )
            })
            .collect();
        println!(
            "{}: {} nodes, internal tendon {} cubes ({:.1} cm³){sheet}",
            info.name,
            info.facts.nodes,
            info.facts.internal_tendon_cubes,
            info.facts.internal_tendon_volume * 1e6
        );
    }
    let mut angle = arm.reference_pose()[0].to_degrees();
    let mut activation = RESTING;
    let started = std::time::Instant::now();
    bodies.start(&skeleton, &elbow(angle), &vec![activation; GROUP.len()])?;
    let index = |name: &str| bodies.body(name).ok_or("no such body");
    let (biceps, brachialis) = (index("biceps_long")?, index("brachialis")?);
    let shape = |bodies: &TissueArm, i: usize| {
        (
            bodies
                .thickness(i, &frame.anterior, (0.3, 0.7))
                .unwrap_or(f64::NAN),
            bodies
                .thickness(i, &frame.lateral, (0.3, 0.7))
                .unwrap_or(f64::NAN),
        )
    };
    let mut total_iterations = 0;
    let mut relaxed: Option<Relaxed> = None;
    println!(
        "\n| elbow | activation | brachialis pennation to the humerus, sagittal: reference, now | \
         whole mid-belly | to its tendon (cube_deformation) | biceps long thickness, width | \
         brachialis thickness, width | pulls (biceps long, short, brachialis, brachioradialis) | \
         iterations, s |\n|---|---|---|---|---|---|---|---|---|"
    );
    for (target, wanted) in [
        (80.0, &[RESTING, 0.3, 1.0][..]),
        (90.0, &[RESTING, 1.0][..]),
    ] {
        let turns = (target - angle).abs().ceil().max(1.0) as usize;
        let from = angle;
        for turn in 1..=turns {
            let next = from + (target - from) * turn as f64 / turns as f64;
            let (_, n) = advance(
                &mut bodies,
                &skeleton,
                (angle, activation),
                (next, activation),
                0.01,
                3,
            )?;
            total_iterations += n;
            angle = next;
        }
        for &level in wanted {
            let ramps = ((level - activation).abs() / ACTIVATION_STEP)
                .ceil()
                .max(1.0) as usize;
            let start = activation;
            let mut load = None;
            for ramp in 1..=ramps {
                let next = start + (level - start) * ramp as f64 / ramps as f64;
                let (found, n) = advance(
                    &mut bodies,
                    &skeleton,
                    (angle, activation),
                    (angle, next),
                    0.01,
                    3,
                )?;
                total_iterations += n;
                activation = next;
                load = Some(found);
            }
            let mut load = load.ok_or("no step")?;
            // Settle: 50 ms steps until the brachialis pull changes by less
            // than a thousandth (at most 1 s).
            let mut pull = insertion_pull(&bodies, brachialis, &load);
            for _ in 0..20 {
                let (found, n) = advance(
                    &mut bodies,
                    &skeleton,
                    (angle, activation),
                    (angle, activation),
                    0.05,
                    3,
                )?;
                total_iterations += n;
                load = found;
                let now = insertion_pull(&bodies, brachialis, &load);
                let drift = (now - pull).abs() / now.abs().max(1e-9);
                pull = now;
                if drift < 1e-3 {
                    break;
                }
            }
            let [sagittal, whole] = pennation(&frame, &bodies, brachialis).ok_or("no pennation")?;
            if let Some((rest, now)) = mean_fibre_angle(&frame, &bodies, brachialis) {
                println!(
                    "|   brachialis's mean fibre to the humerus: reference {:.1}°, now {:.1}° |",
                    rest.to_degrees(),
                    now.to_degrees()
                );
            }
            let tendon = bodies
                .cube_deformation(brachialis)
                .ok_or("no deformation")?;
            let (b, br) = (shape(&bodies, biceps), shape(&bodies, brachialis));
            let pulls: Vec<String> = (0..bodies.bodies.len())
                .map(|i| format!("{:.1}", insertion_pull(&bodies, i, &load)))
                .collect();
            println!(
                "| {angle:.1}° | {activation:.2} | {:.1}°, {:.1}° | {:.1}°, {:.1}° | {:.1}°, {:.1}° | \
                 {:.1}, {:.1} mm | {:.1}, {:.1} mm | {} N | {total_iterations}, {:.0} |",
                sagittal.0.to_degrees(),
                sagittal.1.to_degrees(),
                whole.0.to_degrees(),
                whole.1.to_degrees(),
                tendon.tendon_angle_reference.to_degrees(),
                tendon.tendon_angle_now.to_degrees(),
                b.0 * 1e3,
                b.1 * 1e3,
                br.0 * 1e3,
                br.1 * 1e3,
                pulls.join(", "),
                started.elapsed().as_secs_f64()
            );
            let sites = outline(&frame, &bodies);
            // `TRANSVERSE_PROFILE`: each body's section area from 30 % to
            // 95 % of the upper arm's length, to see where volume goes.
            if std::env::var("TRANSVERSE_PROFILE").is_ok() {
                for step in 6..=19 {
                    let share = f64::from(step) * 0.05;
                    let level = frame.top + share * frame.length;
                    let areas: Vec<String> = bodies
                        .bodies
                        .iter()
                        .enumerate()
                        .map(|(i, info)| {
                            let positions = bodies.tissue.surface_positions(i);
                            let (_, a) = section(&frame, &positions, &info.triangles, level);
                            format!("{:.1}", a * 1e4)
                        })
                        .collect();
                    println!(
                        "|   profile {:.0} % | areas {} cm² |",
                        share * 100.0,
                        areas.join(", ")
                    );
                }
            }
            for (site, (thick, wide, area)) in SITES.iter().zip(&sites) {
                println!(
                    "|   site +{:.0} cm | group thickness {:.2} cm, width {:.2} cm, cross-section \
                     {:.1} cm² |",
                    site * 100.0,
                    thick * 100.0,
                    wide * 100.0,
                    area * 1e4
                );
            }
            if (level - RESTING).abs() < 1e-12 && relaxed.is_none() {
                relaxed = Some((b, br, sites));
            } else if (level - 0.3).abs() < 1e-12 {
                if let Some((b0, br0, sites0)) = &relaxed {
                    let percent = |now: f64, then: f64| 100.0 * (now / then - 1.0);
                    let (dt, dw) = (percent(b.0, b0.0), percent(b.1, b0.1));
                    let ratio = if dw > 0.0 { dt / dw } else { f64::INFINITY };
                    println!(
                        "\nbiceps long, relaxed → 0.3 at {angle:.0}°: thickness {dt:+.1} %, width \
                         {dw:+.1} %; thickening ÷ widening {ratio:.2}; the owner's test (≥ 4, \
                         width −20 % to +5 %): {}",
                        if ratio >= 4.0 && (-20.0..=5.0).contains(&dw) {
                            "passes"
                        } else {
                            "FAILS"
                        }
                    );
                    println!(
                        "brachialis, relaxed → 0.3: thickness {:+.1} %, width {:+.1} %",
                        percent(br.0, br0.0),
                        percent(br.1, br0.1)
                    );
                    println!(
                        "\n| site | thickness change: model, akagi2011 | width change | \
                         cross-section change |\n|---|---|---|---|"
                    );
                    for k in 0..SITES.len() {
                        let measured = |m: &[[f64; 6]; 2]| percent(m[1][k], m[0][k]);
                        println!(
                            "| +{:.0} cm | {:+.1} %, {:+.1} % | {:+.1} %, {:+.1} % | {:+.1} %, {:+.1} % |",
                            SITES[k] * 100.0,
                            percent(sites[k].0, sites0[k].0),
                            measured(&AKAGI_THICKNESS),
                            percent(sites[k].1, sites0[k].1),
                            measured(&AKAGI_WIDTH),
                            percent(sites[k].2, sites0[k].2),
                            measured(&AKAGI_AREA)
                        );
                    }
                    println!();
                }
            }
        }
        // Relax before the elbow turns further.
        let ramps = ((RESTING - activation).abs() / ACTIVATION_STEP)
            .ceil()
            .max(1.0) as usize;
        let start = activation;
        for ramp in 1..=ramps {
            let next = start + (RESTING - start) * ramp as f64 / ramps as f64;
            let (_, n) = advance(
                &mut bodies,
                &skeleton,
                (angle, activation),
                (angle, next),
                0.01,
                3,
            )?;
            total_iterations += n;
            activation = next;
        }
    }
    Ok(())
}
