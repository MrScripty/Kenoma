//! The elbow's ligaments as deformable bodies (issue I39, first round):
//! their shape against the published measurements, their calibration, and
//! the passive elbow they hold against cadaver laxity tests, beside the
//! line-bundle elbow on the same tests.
//!
//! Run with `--nocapture` to see the tables.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::time::Instant;

use biomech::joint::statics::{StaticSettings, StaticSolution, StaticsError};
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::ligament_solids::{
    pull_stiffness, LigamentSolidOptions, LigamentSolidsDefinition,
};
use biomech_arm::real_elbow::{
    ElbowDefinition, ElbowError, ElbowOptions, LigamentModel, Loads, RealElbow, ATLAS_ELBOW_JSON,
};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::DVector;

const HELD: [&str; 6] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "forearm_pronation",
    "wrist_flexion",
    "wrist_deviation",
];

fn definitions() -> Result<(ArmDefinition, ElbowDefinition), Box<dyn Error>> {
    Ok((
        serde_json::from_str(ATLAS_ARM_JSON)?,
        serde_json::from_str(ATLAS_ELBOW_JSON)?,
    ))
}

/// The elbow without gravity, other joints held, ligaments as lines or bodies.
fn elbow(solid: bool, cut: &[&str]) -> Result<RealElbow, Box<dyn Error>> {
    let (mut arm, elbow) = definitions()?;
    arm.gravity = [0.0; 3];
    let options = ElbowOptions {
        cut: cut.iter().map(|name| name.to_string()).collect(),
        ligaments: if solid {
            LigamentModel::atlas_solids(LigamentSolidOptions::default())?
        } else {
            LigamentModel::Lines
        },
        ..ElbowOptions::default()
    };
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        elbow,
        Tendon::Rigid,
        &options,
    )?)
}

fn at_flexion(elbow: &RealElbow, degrees: f64) -> DVector<f64> {
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    q[elbow.coordinates.flexion] = degrees.to_radians();
    q
}

/// Rest pose at `angle`, reached through the angles before it.
fn rest_at(elbow: &RealElbow, angle: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut q = at_flexion(elbow, 0.0);
    let steps = (angle / 15.0).ceil().max(1.0) as usize;
    for step in 1..=steps {
        q[c.flexion] = (angle * step as f64 / steps as f64).to_radians();
        q = elbow.settle(&q, &c.loose(), &Loads::default())?.q;
    }
    Ok(q)
}

#[test]
#[ignore = "measurement of cost: run with --ignored --nocapture"]
fn measure_one_balance_of_the_solid_elbow() -> TestResult {
    let started = Instant::now();
    let solid = elbow(true, &[])?;
    println!("assembled in {:.1} s", started.elapsed().as_secs_f64());
    let c = solid.coordinates;
    for angle in [30.0, 60.0, 90.0] {
        let started = Instant::now();
        let q = rest_at(&solid, angle)?;
        println!(
            "rest at {angle}° in {:.1} s: slides {:.3} {:.3} {:.3} mm, valgus {:.2}°, axial {:.2}°",
            started.elapsed().as_secs_f64(),
            1e3 * q[c.slides[0]],
            1e3 * q[c.slides[1]],
            1e3 * q[c.slides[2]],
            q[c.valgus].to_degrees(),
            q[c.axial].to_degrees()
        );
        let started = Instant::now();
        let loads = Loads {
            coordinate_forces: vec![(c.valgus, 2.0)],
            ..Loads::default()
        };
        match solid.settle(&q, &c.loose(), &loads) {
            Ok(found) => println!(
                "2 N·m valgus at {angle}°: {:+.2}° in {:.1} s ({} iterations)",
                (found.q[c.valgus] - q[c.valgus]).to_degrees(),
                started.elapsed().as_secs_f64(),
                found.iterations
            ),
            Err(ElbowError::Statics(StaticsError::NotConverged {
                iterations,
                imbalance,
            })) => {
                println!(
                    "2 N·m valgus at {angle}°: no balance after {iterations} ({imbalance:.2e} J)"
                )
            }
            Err(error) => return Err(error.into()),
        }
        if let Some(state) = solid.solid_state(&q)? {
            println!(
                "tissue: {} steps, {} iterations, residual {:.1e} N",
                state.steps, state.solve.iterations, state.solve.residual
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "diagnostic: run with --ignored --nocapture"]
fn trace_the_bodies_through_flexion_on_the_hinge() -> TestResult {
    let contact = std::env::var("LIGAMENT_CONTACT").map_or(true, |v| v != "0");
    let (mut arm, definition) = definitions()?;
    arm.gravity = [0.0; 3];
    let mut chosen = LigamentSolidOptions {
        contact,
        ..LigamentSolidOptions::default()
    };
    if let Ok(only) = std::env::var("LIGAMENT_ONLY") {
        let all = biomech_arm::ligament_solids::LigamentSolidsDefinition::atlas()?;
        chosen.cut = all
            .structures
            .iter()
            .filter(|s| !only.split(',').any(|name| name == s.name))
            .map(|s| s.name.clone())
            .collect();
    }
    let options = ElbowOptions {
        ligaments: LigamentModel::atlas_solids(chosen)?,
        ..ElbowOptions::default()
    };
    let elbow = RealElbow::assemble(arm.holding(&HELD), definition, Tendon::Rigid, &options)?;
    let c = elbow.coordinates;
    let mut q = elbow.arm.reference_pose();
    for step in 0..=24 {
        let angle = 5.0 * step as f64;
        q[c.flexion] = angle.to_radians();
        let started = Instant::now();
        match elbow.solid_state(&q) {
            Ok(Some(state)) => {
                let humerus = elbow.arm.body("humerus").ok_or("no humerus")?.link;
                let names: Vec<String> = elbow
                    .solid_ligaments
                    .as_ref()
                    .map(|solids| solids.bodies().iter().map(|b| b.name.clone()).collect())
                    .unwrap_or_default();
                let pulls: Vec<String> = state
                    .binding_forces
                    .iter()
                    .zip(&names)
                    .map(|(forces, name)| format!("{name} {:.1} N", forces[humerus].norm()))
                    .collect();
                let touching: Vec<String> = state
                    .contact_forces
                    .iter()
                    .zip(&names)
                    .map(|(forces, name)| {
                        format!("{name} {:.1}", forces.iter().map(|f| f.norm()).sum::<f64>())
                    })
                    .collect();
                println!(
                    "{angle:5.1}°: {} steps, {} iterations ({} positive), residual {:.1e} N, energy {:.2} mJ, {:.2} s; pull on the humerus: {}; contact: {}",
                    state.steps,
                    state.solve.iterations,
                    state.solve.positive_steps,
                    state.solve.residual,
                    1e3 * state.energy,
                    started.elapsed().as_secs_f64(),
                    pulls.join(", "),
                    touching.join(", ")
                )
            }
            Ok(None) => return Err("no bodies".into()),
            Err(error) => {
                println!("{angle:5.1}°: {error}");
                break;
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Passive tests against cadaver measurements, for both kinds of ligament.

/// The balance search's settings for the passive tests: a millinewton-
/// metre per radian of the turns' characteristic step, well below what the
/// tests resolve.
fn statics() -> StaticSettings {
    StaticSettings {
        tolerance: 1e-8,
        max_iterations: 200,
    }
}

/// The balance along `free` from `start` under `loads`; `None` when there
/// is none (the joint comes apart, or the search gives up).
fn balance(
    elbow: &RealElbow,
    start: &DVector<f64>,
    free: &[usize],
    loads: &Loads,
) -> Result<Option<StaticSolution>, Box<dyn Error>> {
    match elbow.settle_observed(start, free, loads, statics(), &mut |_| {}) {
        Ok(found) => Ok(Some(found)),
        Err(ElbowError::Statics(StaticsError::NotConverged { .. } | StaticsError::Element(_))) => {
            Ok(None)
        }
        Err(error) => Err(error.into()),
    }
}

/// The unloaded rest pose at `angle`, reached in steps of at most 15°.
fn rest(elbow: &RealElbow, angle: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut q = at_flexion(elbow, 0.0);
    let steps = (angle / 15.0).ceil().max(1.0) as usize;
    for step in 1..=steps {
        q[c.flexion] = (angle * step as f64 / steps as f64).to_radians();
        q = balance(elbow, &q, &c.loose(), &Loads::default())?
            .ok_or("no rest pose")?
            .q;
    }
    Ok(q)
}

/// Valgus moment (N·m) that holds the forearm `degrees` beyond its rest
/// pose, the other loose coordinates free.
fn held_valgus(
    elbow: &RealElbow,
    rest: &DVector<f64>,
    degrees: &[f64],
) -> Result<Vec<f64>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let free = [c.slides[0], c.slides[1], c.slides[2], c.axial];
    let mut q = rest.clone();
    let mut moments = Vec::with_capacity(degrees.len());
    for turn in degrees {
        q[c.valgus] = rest[c.valgus] + turn.to_radians();
        let found = balance(elbow, &q, &free, &Loads::default())?.ok_or("no balance")?;
        q = found.q.clone();
        moments.push(-found.net_force[c.valgus]);
    }
    Ok(moments)
}

/// Valgus rotation (degrees) from rest under each valgus moment (N·m) in
/// turn; `None` from the first moment the joint does not hold.
fn valgus_under(
    elbow: &RealElbow,
    rest: &DVector<f64>,
    moments: &[f64],
) -> Result<Vec<Option<f64>>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut q = rest.clone();
    let mut out = Vec::with_capacity(moments.len());
    let mut held = true;
    for moment in moments {
        if !held {
            out.push(None);
            continue;
        }
        let loads = Loads {
            coordinate_forces: vec![(c.valgus, *moment)],
            ..Loads::default()
        };
        match balance(elbow, &q, &c.loose(), &loads)? {
            Some(found) => {
                out.push(Some((found.q[c.valgus] - rest[c.valgus]).to_degrees()));
                q = found.q;
            }
            None => {
                held = false;
                out.push(None);
            }
        }
    }
    Ok(out)
}

/// Least-squares slope through the origin and the points.
fn slope(points: &[(f64, f64)]) -> f64 {
    let (xy, xx) = points
        .iter()
        .fold((0.0, 0.0), |(xy, xx), (x, y)| (xy + x * y, xx + x * x));
    xy / xx
}

fn label(solid: bool) -> &'static str {
    if solid {
        "bodies"
    } else {
        "lines "
    }
}

/// Distance between the anterior bundle's attachments in pose `q`: the
/// footprint centres of the body, or the mean of the two line bands'
/// end-to-end distances.
fn anterior_bundle_span(elbow: &RealElbow, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    if let Some(state) = elbow.solid_state(q)? {
        let solids = elbow.solid_ligaments.as_ref().ok_or("no bodies")?;
        let index = solids
            .body("mcl_anterior_bundle")
            .ok_or("no anterior bundle")?;
        let definition = biomech_arm::ligament_solids::LigamentSolidsDefinition::atlas()?;
        let structure = definition
            .structure("mcl_anterior_bundle")
            .ok_or("no anterior bundle")?;
        let [from, to] = structure.footprint_centres;
        let x = &state.positions[index];
        return Ok((x[to] - x[from]).norm());
    }
    let state = elbow.state(q)?;
    let bands: Vec<f64> = state
        .ligaments
        .iter()
        .filter(|(name, _)| name.starts_with("mcl_anterior_bundle"))
        .map(|(_, bundle)| {
            let (first, last) = (bundle.points[0], bundle.points[bundle.points.len() - 1]);
            (last - first).norm()
        })
        .collect();
    Ok(bands.iter().sum::<f64>() / bands.len() as f64)
}

fn validation_row(key: &str) -> Result<(f64, f64), Box<dyn Error>> {
    let rows = common::measurements("i_elbow_ligament_validation.csv")?;
    let found = rows
        .iter()
        .find(|row| row.get("key").is_some_and(|value| value == key))
        .ok_or_else(|| format!("no row {key}"))?;
    Ok((
        common::number(found, "si_value")?,
        common::number(found, "si_spread").unwrap_or(f64::NAN),
    ))
}

#[test]
#[ignore = "long (about an hour with the bodies): run with --ignored --nocapture; the outputs are logged in models/arm/ligament-solid-report.md"]
fn valgus_at_90_degrees_against_roth_huffman_and_solitro() -> TestResult {
    for solid in [false, true] {
        let started = Instant::now();
        let intact = elbow(solid, &[])?;
        let released = elbow(solid, &["mcl_anterior_bundle"])?;
        let c = intact.coordinates;
        let degrees = [1.0, 2.0, 3.0, 4.0, 5.0];
        for (state, model) in [("intact", &intact), ("anterior bundle released", &released)] {
            let at_rest = rest(model, 90.0)?;
            let moments = held_valgus(model, &at_rest, &degrees)?;
            let points: Vec<(f64, f64)> = degrees
                .iter()
                .copied()
                .zip(moments.iter().copied())
                .collect();
            println!(
                "{} {state}, 90°, valgus held 1..5° beyond rest: {} N·m; at 5° {:.2} N·m (roth2021: intact 6.23 SD 1.30 and 7.11 SD 3.15, released 1.90 SD 0.54 and 3.31 SD 1.82); slope through rest {:.2} N·m/° (roth2021: intact 2.29 SD 0.57 and 2.16 SD 0.88, released 0.91 SD 0.34 and 1.24 SD 0.65); [{:.0} s]",
                label(solid),
                moments.iter().map(|m| format!("{m:.2}")).collect::<Vec<_>>().join(", "),
                moments[4],
                slope(&points),
                started.elapsed().as_secs_f64()
            );
            // Force control from 0.5 to 5 N·m (solitro2021, huffman2023).
            let loads = [0.5, 1.0, 2.0, 3.0, 4.0, 5.0];
            let turned = valgus_under(model, &at_rest, &loads)?;
            let shown: Vec<String> = turned
                .iter()
                .map(|t| t.map_or("–".into(), |d| format!("{d:.2}")))
                .collect();
            let stiffness = match (turned[0], turned[5]) {
                (Some(low), Some(high)) => format!("{:.2}", 4.5 / (high - low)),
                _ => "none".into(),
            };
            println!(
                "{} {state}, 90°, valgus under 0.5/1/2/3/4/5 N·m: {}°; stiffness 0.5 to 5 N·m {stiffness} N·m/° (solitro2021: intact 1.52 SD 0.51, anterior bundle and transverse ligament cut 1.26 SD 0.32; huffman2023 intact 1.60 to 1.64)",
                label(solid),
                shown.join(" / ")
            );
            if state == "intact" {
                let span_rest = anterior_bundle_span(model, &at_rest)?;
                let pushed = Loads {
                    coordinate_forces: vec![(c.valgus, 5.0)],
                    ..Loads::default()
                };
                if let Some(found) = balance(model, &at_rest, &c.loose(), &pushed)? {
                    let span = anterior_bundle_span(model, &found.q)?;
                    println!(
                        "{} intact, 90°, 5 N·m valgus: anterior bundle attachments {:.2} → {:.2} mm, strain {:.1} % (huffman2023: 8.1 SD 5.7 and 6.4 SD 3.9 %)",
                        label(solid),
                        1e3 * span_rest,
                        1e3 * span,
                        100.0 * (span / span_rest - 1.0)
                    );
                }
            }
        }
        let _ = validation_row;
    }
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; the outputs are logged in models/arm/ligament-solid-report.md"]
fn valgus_laxity_against_flexion_against_liu() -> TestResult {
    let measured = [
        (30.0, 4.76, 1.86),
        (60.0, 3.70, 0.95),
        (90.0, 2.52, 0.80),
        (120.0, 1.17, 0.70),
    ];
    for solid in [false, true] {
        let intact = elbow(solid, &[])?;
        for (angle, mean, sd) in measured {
            let started = Instant::now();
            let at_rest = rest(&intact, angle)?;
            let found = valgus_under(&intact, &at_rest, &[2.0])?;
            println!(
                "{} {angle:3.0}°: valgus under 2 N·m {} (liu2022mcl {mean:.2}° SD {sd:.2}) [{:.0} s]",
                label(solid),
                found[0].map_or("no balance".into(), |d| format!("{d:+.2}°")),
                started.elapsed().as_secs_f64()
            );
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Shape, resolution and calibration.

#[test]
fn the_bodies_have_the_measured_shape_and_two_bricks_through_their_thickness() -> TestResult {
    let definition = LigamentSolidsDefinition::atlas()?;
    // Published values the shapes are compared with (mm): footprint centre
    // to footprint centre at 90°, the widths and thickness used.
    let published = [
        (
            "mcl_anterior_bundle",
            "21.8 (SD 3.3) mm at 90°, ikezu2020; 20.3-22.6 mm over 0-90°, camp2018",
            [3.9, 4.8, 6.5],
            2.5,
        ),
        (
            "mcl_posterior_bundle",
            "12.6 (SD 2.2) mm at 90°, ikezu2020; 15.0-16.4 mm, camp2018",
            [4.4, 4.7, 6.9],
            1.0,
        ),
        (
            "lcl_radial",
            "16.9 (SD 2.9) mm at 90°, kim2002",
            [5.8, 5.8, 8.7],
            2.5,
        ),
        (
            "lcl_lateral_ulnar",
            "48.5 (SD 6.8) mm at 90°, noriego2023; 63.5 mm, kim2002",
            [3.3, 3.3, 14.77],
            1.26,
        ),
    ];
    for (name, length, widths, thickness) in published {
        let structure = definition.structure(name).ok_or("missing body")?;
        let facts = &structure.facts;
        println!(
            "{name}: footprint centres {:.1} mm apart at the atlas pose, {:.1} mm at 90° ({length}); free span {:.1} mm; width {:.1} / {:.1} / {:.1} mm (used {:?}); thickness {:.2} mm; middle section {:.1} mm²; volume {:.0} mm³; {} × {} × {} bricks",
            1e3 * facts.centre_distance,
            1e3 * facts.centre_distance_at_90,
            1e3 * facts.free_length,
            1e3 * facts.widths[0],
            1e3 * facts.widths[1],
            1e3 * facts.widths[2],
            widths,
            1e3 * facts.thickness,
            1e6 * facts.middle_section,
            1e9 * facts.volume,
            facts.divisions[0],
            facts.divisions[1],
            facts.divisions[2]
        );
        // The band is as wide as measured where it was measured, and as thick.
        for (found, wanted) in facts.widths.iter().zip(widths) {
            assert!(
                (found * 1e3 - wanted).abs() < 0.02 * wanted,
                "{name}: width {found}"
            );
        }
        assert!((facts.thickness * 1e3 - thickness).abs() < 1e-9);
        // At least two bricks through the thickness, so the band can bend.
        assert!(facts.divisions[2] >= 2, "{name}");
    }
    // The anterior bundle's middle section against the 12-39 mm² of R8
    // section 6.2 (width times thickness, and the ultrasound value of
    // beason2025 as an upper bound).
    let anterior = definition
        .structure("mcl_anterior_bundle")
        .ok_or("missing body")?;
    let section = 1e6 * anterior.facts.middle_section;
    assert!((12.0..=39.0).contains(&section), "{section} mm²");
    let ring = definition.structure("annular").ok_or("missing ring")?;
    println!(
        "annular: {:.0}° of ring, {:.1} mm high, {:.2} mm thick, {:.1} mm round its middle, volume {:.0} mm³; {} × {} × {} bricks",
        360.0 - 81.25,
        1e3 * ring.facts.widths[0],
        1e3 * ring.facts.thickness,
        1e3 * ring.facts.free_length,
        1e9 * ring.facts.volume,
        ring.facts.divisions[0],
        ring.facts.divisions[1],
        ring.facts.divisions[2]
    );
    assert!(ring.facts.divisions[2] >= 2);
    Ok(())
}

#[test]
fn each_straight_band_is_as_stiff_as_the_spring_it_was_calibrated_to() -> TestResult {
    let definition = LigamentSolidsDefinition::atlas()?;
    for name in ["mcl_anterior_bundle", "mcl_posterior_bundle", "lcl_radial"] {
        let structure = definition.structure(name).ok_or("missing body")?;
        let pull = pull_stiffness(
            &definition,
            structure,
            structure.fibre_scale,
            [0.07, 0.10],
            10,
        )?;
        println!(
            "{name}: pulled, {:.2} N/mm between 7 and 10 % of the free span (target {:.2} N/mm); force at 2, 5 and 10 %: {}",
            1e-3 * pull.stiffness,
            1e-3 * structure.stiffness_target,
            [1, 4, 9]
                .iter()
                .filter_map(|i| pull.points.get(*i))
                .map(|(_, force)| format!("{force:.1} N"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        assert!(
            (pull.stiffness / structure.stiffness_target - 1.0).abs() < 0.01,
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn the_elbow_keeps_its_line_bundles_unless_bodies_are_asked_for() -> TestResult {
    let lines = elbow(false, &[])?;
    assert!(lines.solid_ligaments.is_none());
    assert_eq!(lines.ligaments.len(), 5);
    let bodies = elbow(true, &[])?;
    assert!(bodies.ligaments.is_empty());
    let solids = bodies.solid_ligaments.as_ref().ok_or("no bodies")?;
    assert_eq!(solids.bodies().len(), 5);
    // The bodies have their drawn shape, unloaded but for their reference
    // stretch, in the atlas pose.
    let state = bodies
        .solid_state(&bodies.arm.reference_pose())?
        .ok_or("no state")?;
    assert!(state.solve.converged && state.steps == 1);
    // Cutting by name works on the bodies as on the lines.
    let cut = elbow(true, &["mcl"])?;
    let names: Vec<&str> = cut
        .solid_ligaments
        .as_ref()
        .ok_or("no bodies")?
        .bodies()
        .iter()
        .map(|body| body.name.as_str())
        .collect();
    assert_eq!(names, ["annular", "lcl_radial", "lcl_lateral_ulnar"]);
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; the outputs are logged in models/arm/ligament-solid-report.md"]
fn varus_opening_of_the_radiocapitellar_joint_against_kwak() -> TestResult {
    // kwak2021: under gravity varus with the forearm pronated, cutting the
    // whole lateral ligament-capsule complex widened the radiocapitellar
    // joint by 4 mm (95 % CI 2-5) at 30° and 2 mm (2-3) at 90°. Here: 2 N·m
    // of varus with the forearm held supinated as in the atlas; a proxy,
    // printed and not asserted.
    for solid in [false, true] {
        let cut: &[&str] = if solid { &["lcl", "annular"] } else { &["lcl"] };
        for (state, model) in [
            ("intact", elbow(solid, &[])?),
            ("lateral complex cut", elbow(solid, cut)?),
        ] {
            for angle in [30.0, 90.0] {
                let started = Instant::now();
                let Ok(at_rest) = rest(&model, angle) else {
                    println!(
                        "{} {state}, {angle:.0}°: no rest pose (the joint comes apart unloaded)",
                        label(solid)
                    );
                    continue;
                };
                let gap = |q: &DVector<f64>| -> Result<f64, Box<dyn Error>> {
                    Ok(model
                        .state(q)?
                        .humeroradial
                        .ok_or("no radial head")?
                        .smallest_gap)
                };
                let before = gap(&at_rest)?;
                let c = model.coordinates;
                let loads = Loads {
                    coordinate_forces: vec![(c.valgus, -2.0)],
                    ..Loads::default()
                };
                let shown = match balance(&model, &at_rest, &c.loose(), &loads)? {
                    Some(found) => format!(
                        "varus {:.2}°, radiocapitellar gap {:.2} → {:.2} mm",
                        -(found.q[c.valgus] - at_rest[c.valgus]).to_degrees(),
                        1e3 * before,
                        1e3 * gap(&found.q)?
                    ),
                    None => "no balance (the joint opens without limit)".into(),
                };
                println!(
                    "{} {state}, {angle:.0}°, 2 N·m varus: {shown} [{:.0} s]",
                    label(solid),
                    started.elapsed().as_secs_f64()
                );
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "diagnostic: run with --ignored --nocapture"]
fn diagnose_where_the_valgus_moment_goes_at_90_degrees() -> TestResult {
    for solid in [false, true] {
        let model = elbow(solid, &[])?;
        let c = model.coordinates;
        let at_rest = rest(&model, 90.0)?;
        let humerus = model.arm.body("humerus").ok_or("no humerus")?.link;
        for (how, free) in [
            (
                "slides and axial free",
                vec![c.slides[0], c.slides[1], c.slides[2], c.axial],
            ),
            ("pure turn", Vec::new()),
        ] {
            for turn in [0.0, 2.5, 5.0] {
                let mut q = at_rest.clone();
                q[c.valgus] += f64::to_radians(turn);
                let found = balance(&model, &q, &free, &Loads::default())?.ok_or("no balance")?;
                let state = model.state(&found.q)?;
                let ulnar = state.humeroulnar;
                let radial = state.humeroradial.ok_or("no radial head")?;
                let mut text = format!(
                    "{} {how}, {turn:.1}°: moment {:.2} N·m; slides {:.2} {:.2} {:.2} mm; humero-ulnar {:.0} N, area {:.0} mm², peak {:.2} MPa; humero-radial {:.0} N",
                    label(solid),
                    -found.net_force[c.valgus],
                    1e3 * (found.q[c.slides[0]] - at_rest[c.slides[0]]),
                    1e3 * (found.q[c.slides[1]] - at_rest[c.slides[1]]),
                    1e3 * (found.q[c.slides[2]] - at_rest[c.slides[2]]),
                    ulnar.force_on_surface.norm(),
                    1e6 * ulnar.area,
                    1e-6 * ulnar.peak_pressure,
                    radial.force_on_surface.norm()
                );
                if let (Some(tissue), Some(solids)) =
                    (model.solid_state(&found.q)?, &model.solid_ligaments)
                {
                    for (body, forces) in solids.bodies().iter().zip(&tissue.binding_forces) {
                        text.push_str(&format!("; {} {:.1} N", body.name, forces[humerus].norm()));
                    }
                } else {
                    for (name, bundle) in &state.ligaments {
                        text.push_str(&format!("; {name} {:.1} N", bundle.tension));
                    }
                }
                println!("{text}");
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; the outputs are logged in models/arm/ligament-solid-report.md"]
fn sensitivity_of_the_valgus_response_to_the_reference_stretch() -> TestResult {
    // The reference strains λ₀ − 1 of every column are constructed; here
    // they are scaled (1: as built; 0.5: half the slack and half the
    // stretch; 0: every fibre just taut in the atlas pose).
    for factor in [0.5, 0.0] {
        let (mut arm, definition) = definitions()?;
        arm.gravity = [0.0; 3];
        let options = ElbowOptions {
            ligaments: LigamentModel::atlas_solids(LigamentSolidOptions {
                reference_strain_factor: factor,
                ..LigamentSolidOptions::default()
            })?,
            ..ElbowOptions::default()
        };
        let model = RealElbow::assemble(arm.holding(&HELD), definition, Tendon::Rigid, &options)?;
        let started = Instant::now();
        let at_rest = rest(&model, 90.0)?;
        let moments = held_valgus(&model, &at_rest, &[1.0, 2.0, 3.0, 4.0, 5.0])?;
        let turned = valgus_under(&model, &at_rest, &[0.5, 2.0, 5.0])?;
        println!(
            "reference strains × {factor}: 90°, valgus held 1..5°: {} N·m; under 0.5 / 2 / 5 N·m: {}° [{:.0} s]",
            moments.iter().map(|m| format!("{m:.2}")).collect::<Vec<_>>().join(", "),
            turned
                .iter()
                .map(|t| t.map_or("–".into(), |d| format!("{d:.2}")))
                .collect::<Vec<_>>()
                .join(" / "),
            started.elapsed().as_secs_f64()
        );
    }
    Ok(())
}
