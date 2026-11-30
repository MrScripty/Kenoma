//! The elbow's ligaments as deformable bodies (issue I39, first round):
//! their shape against the published measurements, their calibration, and
//! the passive elbow they hold against cadaver laxity tests, beside the
//! line-bundle elbow on the same tests.
//!
//! Run with `--nocapture` to see the tables. Run the long ignored ones
//! optimised and with several threads, which gives the same numbers bit for
//! bit (`cargo measure`, an alias in `.cargo/config.toml`), for example
//!
//! ```text
//! cargo measure -p biomech_arm --test ligament_solids -- --ignored --nocapture valgus_at_90
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::time::Instant;

use biomech::joint::statics::{StaticSettings, StaticSolution, StaticsError};
use biomech::model::Tendon;
use biomech_arm::cartilage_layers::CartilageOptions;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::ligament_solids::{
    pull_stiffness, LigamentSolidOptions, LigamentSolidsDefinition,
};
use biomech_arm::real_elbow::{
    BodyForce, CartilageModel, ElbowDefinition, ElbowError, ElbowOptions, LigamentModel, Loads,
    RealElbow, ATLAS_ELBOW_JSON,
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

/// The ligament bodies the validation runs use: the atlas bodies, or those
/// of the file named by `LIGAMENTS_JSON` (round 2's, written from the
/// history, to re-run its validation; ligament-solid-report.md, round 3).
fn chosen_definition() -> Result<LigamentSolidsDefinition, Box<dyn Error>> {
    match std::env::var("LIGAMENTS_JSON") {
        Ok(path) => Ok(LigamentSolidsDefinition::from_json(
            &std::fs::read_to_string(path)?,
        )?),
        Err(_) => Ok(LigamentSolidsDefinition::atlas()?),
    }
}

/// The bodies of [`chosen_definition`] with the given options.
fn chosen_solids(options: LigamentSolidOptions) -> Result<LigamentModel, Box<dyn Error>> {
    Ok(LigamentModel::Solids {
        definition: Box::new(chosen_definition()?),
        options,
    })
}

/// The joint surfaces the validation runs use: the elastic foundation, or
/// with `CARTILAGE=layers` the solid layers of round 3.
fn chosen_cartilage() -> Result<CartilageModel, Box<dyn Error>> {
    if std::env::var("CARTILAGE").is_ok_and(|v| v == "layers") {
        Ok(CartilageModel::atlas_layers(CartilageOptions::default())?)
    } else {
        Ok(CartilageModel::Foundation)
    }
}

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
            chosen_solids(LigamentSolidOptions::default())?
        } else {
            LigamentModel::Lines
        },
        cartilage: chosen_cartilage()?,
        ..ElbowOptions::cadaver()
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
#[ignore = "measurement of cost (round 4): run with --ignored --nocapture"]
fn compare_the_probes_of_the_statics_search() -> TestResult {
    // One balance (rest at 15°, from the atlas pose at 0°) with the
    // statics search's differences answered from the last balance's
    // stiffness and by a full balance in every moved pose: the path of
    // the search and its time.
    for linearised in [true, false] {
        let (mut arm, definition) = definitions()?;
        arm.gravity = [0.0; 3];
        let mut options = LigamentSolidOptions::default();
        options.settings.linearised_probes = linearised;
        let model = RealElbow::assemble(
            arm.holding(&HELD),
            definition,
            Tendon::Rigid,
            &ElbowOptions {
                ligaments: chosen_solids(options)?,
                cartilage: chosen_cartilage()?,
                ..ElbowOptions::cadaver()
            },
        )?;
        let c = model.coordinates;
        let q = at_flexion(&model, 15.0);
        let started = Instant::now();
        let found = model.settle_observed(&q, &c.free(), &Loads::default(), statics(), &mut |it| {
            println!(
                "linearised {linearised}: iteration {} imbalance {:.2e} J, added {:.1e}, rejected {} [{:.0} s]",
                it.iteration,
                it.imbalance,
                it.added_stiffness,
                it.rejected_trials,
                started.elapsed().as_secs_f64()
            );
        })?;
        println!(
            "linearised {linearised}: rest at 15° in {} iterations, {:.0} s: slides {:.4} {:.4} {:.4} mm, valgus {:.4}°, axial {:.4}°",
            found.iterations,
            started.elapsed().as_secs_f64(),
            1e3 * found.q[c.slides[0]],
            1e3 * found.q[c.slides[1]],
            1e3 * found.q[c.slides[2]],
            found.q[c.valgus].to_degrees(),
            found.q[c.axial].to_degrees()
        );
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
        ..ElbowOptions::cadaver()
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
        q = balance(elbow, &q, &c.free(), &Loads::default())?
            .ok_or("no rest pose")?
            .q;
    }
    Ok(q)
}

#[test]
#[ignore = "diagnostic (modelling round M-B): run with --ignored --nocapture; REST_TO=90 (degrees), DIAG_MODEL=tokens (see diagnosis_model)"]
fn trace_the_rest_search_through_flexion() -> TestResult {
    // The rest search of the passive tests, step by step, with why each
    // step ends: the bodies' reasons are otherwise reported only as "no
    // rest pose".
    let to: f64 = std::env::var("REST_TO")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(90.0);
    let model = diagnosis_model(&std::env::var("DIAG_MODEL").unwrap_or_default())?;
    let c = model.coordinates;
    let started = Instant::now();
    let mut q = at_flexion(&model, 0.0);
    let steps = (to / 15.0).ceil().max(1.0) as usize;
    for step in 1..=steps {
        q[c.flexion] = (to * step as f64 / steps as f64).to_radians();
        let mut iterations = 0;
        let found = model.settle_observed(&q, &c.free(), &Loads::default(), statics(), &mut |_| {
            iterations += 1
        });
        match found {
            Ok(found) => {
                println!(
                    "{:.0}°: rest after {} iterations; valgus {:+.2}°, axial {:+.2}°, slides {:+.3} {:+.3} {:+.3} mm [{:.0} s]",
                    q[c.flexion].to_degrees(),
                    iterations,
                    found.q[c.valgus].to_degrees(),
                    found.q[c.axial].to_degrees(),
                    1e3 * found.q[c.slides[0]],
                    1e3 * found.q[c.slides[1]],
                    1e3 * found.q[c.slides[2]],
                    started.elapsed().as_secs_f64()
                );
                q = found.q;
            }
            Err(error) => {
                println!(
                    "{:.0}°: no rest after {iterations} iterations: {error} [{:.0} s]",
                    q[c.flexion].to_degrees(),
                    started.elapsed().as_secs_f64()
                );
                return Ok(());
            }
        }
    }
    Ok(())
}

/// Valgus moment (N·m) that holds the forearm `degrees` beyond its rest
/// pose, the other loose coordinates free.
fn held_valgus(
    elbow: &RealElbow,
    rest: &DVector<f64>,
    degrees: &[f64],
) -> Result<Vec<f64>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let free: Vec<usize> = c.free().into_iter().filter(|i| *i != c.valgus).collect();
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
        match balance(elbow, &q, &c.free(), &loads)? {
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
        let definition = chosen_definition()?;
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
    // MODELS=lines,bodies, STATES=intact,released and PARTS=held,force
    // pick the parts run (common::wanted).
    for solid in [false, true] {
        if !common::wanted("MODELS", label(solid).trim()) {
            continue;
        }
        let started = Instant::now();
        let intact = elbow(solid, &[])?;
        let released = elbow(solid, &["mcl_anterior_bundle"])?;
        let c = intact.coordinates;
        let degrees = [1.0, 2.0, 3.0, 4.0, 5.0];
        for (state, key, model) in [
            ("intact", "intact", &intact),
            ("anterior bundle released", "released", &released),
        ] {
            if !common::wanted("STATES", key) {
                continue;
            }
            let at_rest = rest(model, 90.0)?;
            if common::wanted("PARTS", "held") {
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
            }
            if !common::wanted("PARTS", "force") {
                continue;
            }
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
                "{} {state}, 90°, valgus under 0.5/1/2/3/4/5 N·m: {}°; stiffness 0.5 to 5 N·m {stiffness} N·m/° (solitro2021: intact 1.52 SD 0.51, anterior bundle and transverse ligament cut 1.26 SD 0.32; huffman2023 intact 1.60 to 1.64) [{:.0} s]",
                label(solid),
                shown.join(" / "),
                started.elapsed().as_secs_f64()
            );
            if state == "intact" {
                let span_rest = anterior_bundle_span(model, &at_rest)?;
                let pushed = Loads {
                    coordinate_forces: vec![(c.valgus, 5.0)],
                    ..Loads::default()
                };
                if let Some(found) = balance(model, &at_rest, &c.free(), &pushed)? {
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
    // MODELS=lines,bodies and ANGLES=30,60,90,120 pick the parts run.
    for solid in [false, true] {
        if !common::wanted("MODELS", label(solid).trim()) {
            continue;
        }
        let intact = elbow(solid, &[])?;
        for (angle, mean, sd) in measured {
            if !common::wanted("ANGLES", &format!("{angle:.0}")) {
                continue;
            }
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
            1.9,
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
            1.2,
        ),
        (
            "lcl_lateral_ulnar",
            "48.5 (SD 6.8) mm at 90°, noriego2023; 63.5 mm, kim2002",
            // The insertion's width is the pool of noriego2023 (14.77 SD
            // 7.15 mm, 54 limbs) and tokunaga2017 (9.0 SD 2.8 mm, 33 limbs)
            // since elbow ligament round LG1.
            [3.3, 3.3, 12.6],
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
    // The anterior bundle's middle section against R8 section 6.2's check:
    // width times thickness at the intermediate site, here from the in situ
    // calliper measurements of one series (ikezu2020: 4.8 SD 0.9 mm wide,
    // 1.9 SD 0.4 mm thick, so 3.9 x 1.5 = 5.9 to 5.7 x 2.3 = 13.1 mm² within
    // one SD of each; our arithmetic), well inside beason2025's ultrasound
    // value (39 mm²), once the upper bound. Until modelling round M-B the
    // band was 2.5 mm thick and the range R8's 12-39 mm² (5 mm x 2.5 mm
    // below); the in situ thickness (register finding thickness-by-method)
    // puts the section below that arithmetic, not below the measurements.
    let anterior = definition
        .structure("mcl_anterior_bundle")
        .ok_or("missing body")?;
    let section = 1e6 * anterior.facts.middle_section;
    assert!((5.9..=13.1).contains(&section), "{section} mm²");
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
        // The calibration window of ligament-spec.toml: 4 to 7 % of the free
        // span since elbow ligament round LG1 (7 to 10 % before, beyond the
        // anterior bundle's pooled failure strain of 8.18 %).
        let pull = pull_stiffness(
            &definition,
            structure,
            structure.fibre_scale,
            [0.04, 0.07],
            10,
        )?;
        let length = structure.facts.free_length;
        println!(
            "{name}: pulled, {:.2} N/mm between 4 and 7 % of the free span (target {:.2} N/mm); force at {}",
            1e-3 * pull.stiffness,
            1e-3 * structure.stiffness_target,
            pull.points
                .iter()
                .filter(|(shift, _)| [0.021, 0.04, 0.07]
                    .iter()
                    .any(|f| (shift / length - f).abs() < 1e-9))
                .map(|(shift, force)| format!("{:.1} %: {force:.1} N", 100.0 * shift / length))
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
fn the_anterior_bundle_body_under_100_n_against_reynolds() -> TestResult {
    // Elbow ligament round LG1: reynolds2024 (read in full; 11 fresh-frozen
    // arms of male donors, 46 +/- 11 y) distracted the joint to 100 N and
    // took the anterior bundle's stress over its mean marker strain from
    // the start of the test: 98.9 +/- 57.6 MPa per specimen over 30, 60
    // and 90° (R36a). Here the body alone is pulled along the line between
    // its footprint centres from its stress-free state (every reference
    // stretch one), as in the calibration, to 100 N; its stress over strain
    // is 100 N over the middle section, over the free span's strain there.
    // Like for like in the quantity and the load; not in the boundary
    // conditions (the specimens' start state and section are not printed,
    // and the joint, not the bundle, carried the 100 N). Not independent:
    // the body's calibration target (42.7 N/mm) was derived from the same
    // study on this section, so the check shows that the calibration over
    // 4-7 % carries that target through to the study's own quantity. LG1
    // measured 93.8 MPa, with 100 N at 11.7 % strain, beyond the pooled
    // failure strain (8.2 %).
    let (mean, sd) = (98.9, 57.6);
    let definition = LigamentSolidsDefinition::atlas()?;
    let structure = definition
        .structure("mcl_anterior_bundle")
        .ok_or("missing body")?;
    let pull = pull_stiffness(
        &definition,
        structure,
        structure.fibre_scale,
        [0.15, 0.30],
        60,
    )?;
    let length = structure.facts.free_length;
    let target = 100.0;
    let crossing = pull
        .points
        .windows(2)
        .find(|pair| pair[0].1 < target && pair[1].1 >= target)
        .ok_or("the pull never reached 100 N")?;
    let (a, b) = (crossing[0], crossing[1]);
    let shift = a.0 + (target - a.1) / (b.1 - a.1) * (b.0 - a.0);
    let strain = shift / length;
    let section = structure.facts.middle_section;
    let modulus = target / section / strain * 1e-6;
    println!(
        "mcl_anterior_bundle: 100 N at {:.2} mm, {:.1} % of the {:.1} mm free span; stress over strain {modulus:.1} MPa on {:.2} mm² (reynolds2024 {mean:.1} SD {sd:.1} MPa); secant {:.1} N/mm",
        1e3 * shift,
        100.0 * strain,
        1e3 * length,
        1e6 * section,
        1e-3 * target / shift
    );
    assert!(
        (modulus - mean).abs() <= sd,
        "{modulus:.1} MPa against {mean} SD {sd}"
    );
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
    // Five ligaments and the capsule's two sheets (round 2).
    assert_eq!(solids.bodies().len(), 7);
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
    assert_eq!(
        names,
        [
            "annular",
            "lcl_radial",
            "lcl_lateral_ulnar",
            "capsule_anterior",
            "capsule_posterior"
        ]
    );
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
    // MODELS=lines,bodies, STATES=intact,cut and ANGLES=30,90 pick the
    // parts run.
    for solid in [false, true] {
        if !common::wanted("MODELS", label(solid).trim()) {
            continue;
        }
        let cut: &[&str] = if solid { &["lcl", "annular"] } else { &["lcl"] };
        for (state, key, cut) in [
            ("intact", "intact", &[][..]),
            ("lateral complex cut", "cut", cut),
        ] {
            if !common::wanted("STATES", key) {
                continue;
            }
            let model = elbow(solid, cut)?;
            for angle in [30.0, 90.0] {
                if !common::wanted("ANGLES", &format!("{angle:.0}")) {
                    continue;
                }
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
                let shown = match balance(&model, &at_rest, &c.free(), &loads)? {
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

// ---------------------------------------------------------------------------
// The lateral side: why the bodies do not hold varus (round 2).

/// Length of a band's middle line through the centroids of its sections,
/// and the straight distance between its footprint centres, in shape `x`.
fn band_path_and_chord(
    structure: &biomech_arm::ligament_solids::StructureDefinition,
    x: &[nalgebra::Vector3<f64>],
) -> (f64, f64) {
    let centroid = |elements: &[usize]| {
        let mut sum = nalgebra::Vector3::zeros();
        let mut count = 0.0;
        for &element in elements {
            for &node in &structure.elements[element].nodes {
                sum += x[node];
                count += 1.0;
            }
        }
        sum / count
    };
    let points: Vec<_> = structure.sections.iter().map(|s| centroid(s)).collect();
    let path = points.windows(2).map(|w| (w[1] - w[0]).norm()).sum();
    let [from, to] = structure.footprint_centres;
    (path, (x[to] - x[from]).norm())
}

/// Largest and mean fibre stretch over the stress-free length (the measured
/// stretch times the band's reference stretch) of a body's elements.
fn fibre_stretch_summary(
    structure: &biomech_arm::ligament_solids::StructureDefinition,
    x: &[nalgebra::Vector3<f64>],
) -> Result<(f64, f64), Box<dyn Error>> {
    let stretches = structure.fibre_stretches(x)?;
    let (mut largest, mut sum, mut count) = (0.0_f64, 0.0, 0.0);
    for (element, points) in structure.elements.iter().zip(&stretches) {
        let reference = structure.bands[element.band].reference_stretch;
        for stretch in points {
            let total = stretch * reference;
            largest = largest.max(total);
            sum += total;
            count += 1.0;
        }
    }
    Ok((largest, sum / count))
}

/// One line per lateral body in pose `q`: fibre stretch, pull on the
/// humerus and on the ulna, path and chord, contact force, and for the
/// radial collateral ligament how far its tied end has moved off the ulna
/// since `rest` (the annular ligament's give).
fn lateral_bodies(
    model: &RealElbow,
    q: &DVector<f64>,
    rest: &DVector<f64>,
    rest_tissue: Option<&biomech::joint::solid_ligament::SolidLigamentState>,
) -> Result<String, Box<dyn Error>> {
    let Some(state) = model.solid_state(q)? else {
        let state = model.state(q)?;
        return Ok(state
            .ligaments
            .iter()
            .map(|(name, bundle)| {
                format!(
                    "{name} {:.1} N (length {:.2} mm)",
                    bundle.tension,
                    1e3 * bundle.length
                )
            })
            .collect::<Vec<_>>()
            .join("; "));
    };
    let solids = model.solid_ligaments.as_ref().ok_or("no bodies")?;
    let definition = chosen_definition()?;
    let humerus = model.arm.body("humerus").ok_or("no humerus")?.link;
    let ulna = model.arm.body("ulna").ok_or("no ulna")?.link;
    let radius = model.arm.body("radius").ok_or("no radius")?.link;
    let skeleton = model.arm.model.skeleton();
    let (now, then) = (skeleton.kinematics(q)?, skeleton.kinematics(rest)?);
    let mut parts = Vec::new();
    for (index, body) in solids.bodies().iter().enumerate() {
        if !(body.name.starts_with("lcl") || body.name == "annular") {
            continue;
        }
        let structure = definition.structure(&body.name).ok_or("no structure")?;
        let x = &state.positions[index];
        let (largest, mean) = fibre_stretch_summary(structure, x)?;
        let mut text = format!(
            "{}: fibre stretch largest {largest:.4}, mean {mean:.4}; pull on humerus {:.1} N, ulna {:.1} N, radius {:.1} N; contact {:.1} N",
            body.name,
            state.binding_forces[index][humerus].norm(),
            state.binding_forces[index][ulna].norm(),
            state.binding_forces[index][radius].norm(),
            state.contact_forces[index]
                .iter()
                .map(|f| f.norm())
                .sum::<f64>()
        );
        if !structure.sections.is_empty() {
            let (path, chord) = band_path_and_chord(structure, x);
            let (built, built_chord) = band_path_and_chord(
                structure,
                &structure
                    .nodes
                    .iter()
                    .map(|p| nalgebra::Vector3::new(p[0], p[1], p[2]))
                    .collect::<Vec<_>>(),
            );
            text.push_str(&format!(
                "; middle line {:.2} mm (built {:.2}), footprint chord {:.2} mm (built {:.2})",
                1e3 * path,
                1e3 * built,
                1e3 * chord,
                1e3 * built_chord
            ));
        }
        if body.name == "lcl_radial" {
            if let Some(before) = rest_tissue {
                let tied: Vec<usize> = definition
                    .ties
                    .iter()
                    .filter(|tie| tie.from == "lcl_radial")
                    .map(|tie| tie.node)
                    .collect();
                let (r0, o0) = (then.rotation(ulna)?, then.origin(ulna)?);
                let (r1, o1) = (now.rotation(ulna)?, now.origin(ulna)?);
                let mut moved = 0.0_f64;
                for node in &tied {
                    let p0 = before.positions[index][*node];
                    let carried = r1 * (r0.transpose() * (p0 - o0)) + o1;
                    moved = moved.max((x[*node] - carried).norm());
                }
                text.push_str(&format!(
                    "; tied end off the ulna by up to {:.2} mm since rest",
                    1e3 * moved
                ));
            }
        }
        parts.push(text);
    }
    Ok(parts.join("\n    "))
}

#[test]
fn every_contact_point_the_definition_names_takes_part() -> TestResult {
    // A contact point that starts within the contact's reach of the bone,
    // as the element's distance grid reads it, is dropped when the element
    // is built. Count what is kept against what the definition names.
    let definition = LigamentSolidsDefinition::atlas()?;
    let model = elbow(true, &[])?;
    let solids = model.solid_ligaments.as_ref().ok_or("no bodies")?;
    for body in solids.bodies() {
        let structure = definition.structure(&body.name).ok_or("no structure")?;
        for (named, kept) in structure.contacts.iter().zip(&body.contacts) {
            println!(
                "{} against {}: {} of {} points take part (offset {:.2} mm)",
                body.name,
                named.obstacle,
                kept.surface.points.len(),
                named.nodes.len(),
                1e3 * named.offset
            );
            // Round 1 kept 38 of the annular ligament's 259 points.
            assert!(
                kept.surface.points.len() as f64 >= 0.98 * named.nodes.len() as f64,
                "{} against {}",
                body.name,
                named.obstacle
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "diagnostic (round 2, step 1): run with --ignored --nocapture; LATERAL_CUT=name,name cuts bodies, LATERAL_ANGLES=30,90"]
fn diagnose_the_lateral_side_under_varus() -> TestResult {
    let cut: Vec<String> = std::env::var("LATERAL_CUT")
        .map(|v| {
            v.split(',')
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    let angles: Vec<f64> = std::env::var("LATERAL_ANGLES")
        .map(|v| v.split(',').filter_map(|s| s.parse().ok()).collect())
        .unwrap_or_else(|_| vec![30.0, 90.0]);
    let solid = std::env::var("LATERAL_LINES").map_or(true, |v| v != "1");
    let cut: Vec<&str> = cut.iter().map(String::as_str).collect();
    let flag = |name: &str| std::env::var(name).is_ok_and(|v| v == "1");
    let model = if solid && (flag("LATERAL_RCL_ON_ULNA") || flag("LATERAL_LUCL_LAID")) {
        let mut definition = LigamentSolidsDefinition::atlas()?;
        if flag("LATERAL_RCL_ON_ULNA") {
            // The radial collateral ligament's tied end bound to the ulna
            // instead (the line model's attachment): how much of the
            // lateral laxity is the annular ligament's give.
            let tied: Vec<usize> = definition
                .ties
                .iter()
                .filter(|tie| tie.from == "lcl_radial")
                .map(|tie| tie.node)
                .collect();
            definition.ties.retain(|tie| tie.from != "lcl_radial");
            let structure = definition
                .structures
                .iter_mut()
                .find(|s| s.name == "lcl_radial")
                .ok_or("no radial collateral ligament")?;
            for node in tied {
                structure
                    .bound
                    .push(biomech_arm::ligament_solids::BoundDefinition {
                        node,
                        body: "ulna".into(),
                    });
            }
        }
        if flag("LATERAL_LUCL_LAID") {
            // The lateral ulnar collateral ligament stress-free as laid.
            let structure = definition
                .structures
                .iter_mut()
                .find(|s| s.name == "lcl_lateral_ulnar")
                .ok_or("no lateral ulnar collateral ligament")?;
            for band in &mut structure.bands {
                band.reference_stretch = 1.0;
            }
        }
        let (mut arm, elbow_definition) = definitions()?;
        arm.gravity = [0.0; 3];
        RealElbow::assemble(
            arm.holding(&HELD),
            elbow_definition,
            Tendon::Rigid,
            &ElbowOptions {
                cut: cut.iter().map(|name| name.to_string()).collect(),
                ligaments: LigamentModel::Solids {
                    definition: Box::new(definition),
                    options: LigamentSolidOptions::default(),
                },
                ..ElbowOptions::cadaver()
            },
        )?
    } else {
        elbow(solid, &cut)?
    };
    let c = model.coordinates;
    for angle in angles {
        let started = Instant::now();
        let at_rest = rest(&model, angle)?;
        let tissue = model.solid_state(&at_rest)?;
        let gap = |q: &DVector<f64>| -> Result<f64, Box<dyn Error>> {
            Ok(model
                .state(q)?
                .humeroradial
                .ok_or("no radial head")?
                .smallest_gap)
        };
        println!(
            "{} cut {cut:?}, {angle:.0}°, rest [{:.0} s]: radiocapitellar gap {:.2} mm\n    {}",
            label(solid),
            started.elapsed().as_secs_f64(),
            1e3 * gap(&at_rest)?,
            lateral_bodies(&model, &at_rest, &at_rest, tissue.as_ref())?
        );
        let mut q = at_rest.clone();
        for moment in [0.5, 1.0, 2.0] {
            let loads = Loads {
                coordinate_forces: vec![(c.valgus, -moment)],
                ..Loads::default()
            };
            match balance(&model, &q, &c.free(), &loads)? {
                Some(found) => {
                    q = found.q;
                    println!(
                        "  {moment} N·m varus: {:.2}°, slides {:+.2} {:+.2} {:+.2} mm, axial {:+.2}°, gap {:.2} mm [{:.0} s]\n    {}",
                        -(q[c.valgus] - at_rest[c.valgus]).to_degrees(),
                        1e3 * (q[c.slides[0]] - at_rest[c.slides[0]]),
                        1e3 * (q[c.slides[1]] - at_rest[c.slides[1]]),
                        1e3 * (q[c.slides[2]] - at_rest[c.slides[2]]),
                        (q[c.axial] - at_rest[c.axial]).to_degrees(),
                        1e3 * gap(&q)?,
                        started.elapsed().as_secs_f64(),
                        lateral_bodies(&model, &q, &at_rest, tissue.as_ref())?
                    );
                }
                None => {
                    println!("  {moment} N·m varus: no balance");
                    break;
                }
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
            ligaments: chosen_solids(LigamentSolidOptions {
                reference_strain_factor: factor,
                ..LigamentSolidOptions::default()
            })?,
            cartilage: chosen_cartilage()?,
            ..ElbowOptions::cadaver()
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

// ---------------------------------------------------------------------------
// Round 2: the radius freed on the ulna, and gravity varus.

/// The elbow with the given options, other joints held, with `gravity`.
fn elbow_with(options: ElbowOptions, gravity: [f64; 3]) -> Result<RealElbow, Box<dyn Error>> {
    let (mut arm, elbow) = definitions()?;
    arm.gravity = gravity;
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        elbow,
        Tendon::Rigid,
        &options,
    )?)
}

fn solid_options(cut: &[&str], radius_free: bool) -> Result<ElbowOptions, Box<dyn Error>> {
    Ok(ElbowOptions {
        cut: cut.iter().map(|name| name.to_string()).collect(),
        ligaments: chosen_solids(LigamentSolidOptions::default())?,
        cartilage: chosen_cartilage()?,
        radius_free,
        ..ElbowOptions::cadaver()
    })
}

#[test]
fn the_radius_is_freed_on_the_ulna_only_with_the_ligament_bodies() -> TestResult {
    // With the lines nothing would hold the radial head in the notch.
    let lines = elbow_with(
        ElbowOptions {
            radius_free: true,
            ..ElbowOptions::cadaver()
        },
        [0.0; 3],
    );
    assert!(matches!(lines, Err(error) if error.to_string().contains("annular")));
    let hinged = elbow_with(solid_options(&[], false)?, [0.0; 3])?;
    assert!(hinged.coordinates.radius_slides.is_none() && hinged.radioulnar.is_none());
    let freed = elbow_with(solid_options(&[], true)?, [0.0; 3])?;
    let slides = freed.coordinates.radius_slides.ok_or("no slides")?;
    assert_eq!(
        freed.arm.coordinates.len(),
        hinged.arm.coordinates.len() + 2
    );
    assert_eq!(freed.coordinates.free().len(), 7);
    assert!(slides.iter().all(|i| freed.coordinates.is_slide(*i)));
    // In the atlas pose the head sits in the notch with the stated gap and
    // carries nothing.
    let q = freed.arm.reference_pose();
    let state = freed.state(&q)?;
    let pruj = state.radioulnar.ok_or("no radio-ulnar joint")?;
    let definition = LigamentSolidsDefinition::atlas()?;
    let joint = definition.radioulnar.ok_or("no joint in the definition")?;
    println!(
        "radio-ulnar joint in the atlas pose: smallest gap {:.3} mm (clearance {:.3} mm), force {:.2} N",
        1e3 * pruj.smallest_gap,
        1e3 * joint.clearance,
        pruj.force_on_surface.norm()
    );
    assert!((pruj.smallest_gap - joint.clearance).abs() < 1e-6);
    assert!(pruj.force_on_surface.norm() < 1e-9);
    Ok(())
}

/// One line about the radius on the ulna in pose `q`: its slides, the
/// notch's and the ring's push on it.
fn radius_on_ulna(model: &RealElbow, q: &DVector<f64>) -> Result<String, Box<dyn Error>> {
    let c = model.coordinates;
    let Some([a, b]) = c.radius_slides else {
        return Ok(String::new());
    };
    let state = model.state(q)?;
    let pruj = state.radioulnar.ok_or("no radio-ulnar joint")?;
    let mut ring = 0.0;
    if let (Some(tissue), Some(solids)) = (model.solid_state(q)?, &model.solid_ligaments) {
        if let Some(index) = solids.body("annular") {
            ring = tissue.contact_forces[index].iter().map(|f| f.norm()).sum();
        }
    }
    Ok(format!(
        "radius slid {:+.2} mm towards the notch and {:+.2} mm across it; notch on head {:.1} N (gap {:.2} mm), ring on head {:.1} N",
        1e3 * q[a],
        1e3 * q[b],
        pruj.force_on_surface.norm(),
        1e3 * pruj.smallest_gap,
        ring
    ))
}

#[test]
#[ignore = "long (round 2, step 2): run with --ignored --nocapture; the outputs are logged in models/arm/ligament-solid-report.md"]
fn the_annular_ligament_holds_the_freed_radius() -> TestResult {
    // RADIUS=hinged,free and ANGLES=30,90 pick the parts run.
    for radius_free in [false, true] {
        if !common::wanted("RADIUS", if radius_free { "free" } else { "hinged" }) {
            continue;
        }
        let model = elbow_with(solid_options(&[], radius_free)?, [0.0; 3])?;
        let c = model.coordinates;
        for angle in [30.0, 90.0] {
            if !common::wanted("ANGLES", &format!("{angle:.0}")) {
                continue;
            }
            let started = Instant::now();
            let Ok(at_rest) = rest(&model, angle) else {
                println!("radius free {radius_free}, {angle:.0}°: no rest pose");
                continue;
            };
            println!(
                "radius free {radius_free}, {angle:.0}°, rest [{:.0} s]: {}",
                started.elapsed().as_secs_f64(),
                radius_on_ulna(&model, &at_rest)?
            );
            for (name, moment) in [("varus", -2.0), ("valgus", 2.0)] {
                let loads = Loads {
                    coordinate_forces: vec![(c.valgus, moment)],
                    ..Loads::default()
                };
                let shown = match balance(&model, &at_rest, &c.free(), &loads)? {
                    Some(found) => format!(
                        "{:.2}°; {}",
                        (found.q[c.valgus] - at_rest[c.valgus]).to_degrees().abs(),
                        radius_on_ulna(&model, &found.q)?
                    ),
                    None => "no balance".into(),
                };
                println!(
                    "  2 N·m {name}: {shown} [{:.0} s]",
                    started.elapsed().as_secs_f64()
                );
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Modelling round M-B: checks of the radial head on the ulna and of the
// intact joint under small varus loads (register findings
// annular-joint-translation, intact-varus-small, lateral-origin-placement).

/// The middle of the radial head's dish in the reference pose: the point of
/// the radius the radial head's translations are measured at.
fn radial_head_point(definition: &ElbowDefinition) -> nalgebra::Vector3<f64> {
    let pair = &definition.humeroradial;
    nalgebra::Vector3::from(pair.centre)
        + nalgebra::Vector3::from(pair.dish_pole).normalize() * (pair.radius + pair.clearance)
}

/// Where the radial head's point is in pose `q`, in world axes.
fn radial_head_at(
    model: &RealElbow,
    q: &DVector<f64>,
) -> Result<nalgebra::Vector3<f64>, Box<dyn Error>> {
    let kinematics = model.arm.model.skeleton().kinematics(q)?;
    let radius = model
        .arm
        .body(&model.definition.radius)
        .ok_or("no radius")?;
    Ok(model
        .arm
        .carried(radius, &radial_head_point(&model.definition), &kinematics)?)
}

/// A direction fixed to the forearm (given as it points in the reference
/// pose) in pose `q`, in world axes.
fn forearm_direction(
    model: &RealElbow,
    q: &DVector<f64>,
    reference: &nalgebra::Vector3<f64>,
) -> Result<nalgebra::Vector3<f64>, Box<dyn Error>> {
    let kinematics = model.arm.model.skeleton().kinematics(q)?;
    let ulna = model.arm.body(&model.definition.ulna).ok_or("no ulna")?;
    Ok(kinematics.rotation(ulna.link)? * reference)
}

#[test]
#[ignore = "long (modelling round M-B): run with --ignored --nocapture; STATES=intact,cut picks the parts run; the outputs are logged in models/arm/ligament-solid-report.md"]
fn radial_head_translation_on_the_ulna_against_biewener() -> TestResult {
    // biewener2019 (read in full): 8 fresh-frozen arms (5 F, 3 M; 81.6 y)
    // stripped to the proximal radio-ulnar joint and the forearm's
    // ligaments, the distal ulna clamped, 40 N on the proximal radius: the
    // radial head moved 1.5 (SD 1.08) mm anteriorly, 0.7 (SD 1.28) mm
    // laterally and 1.6 (SD 1.57) mm posteriorly intact, and 1.8, 4.1 and
    // 13.9 (SD 4.05) mm with the annular ligament cut. Here: the radius
    // freed on the ulna, the ligament bodies other than the annular ligament
    // and the capsule cut, no humero-radial contact (the humerus was
    // removed), the elbow's coordinates held at 90°, only the radius's two
    // slides free; 40 N on the middle of the radial head's dish, in the
    // forearm's anterior, lateral and posterior directions. The quadrate
    // ligament, oblique cord and interosseous membrane are not modelled, so
    // with the ring cut nothing but the notch holds the head.
    let (_, definition) = definitions()?;
    let anterior = nalgebra::Vector3::from(definition.joints[0].axis).normalize();
    let lateral = nalgebra::Vector3::from(definition.joints[2].axis).normalize();
    for (state, key, cut) in [
        ("intact", "intact", vec!["mcl", "lcl", "capsule"]),
        (
            "annular ligament cut",
            "cut",
            vec!["mcl", "lcl", "capsule", "annular"],
        ),
    ] {
        if !common::wanted("STATES", key) {
            continue;
        }
        let options = ElbowOptions {
            radial_head: false,
            ..solid_options(&cut, true)?
        };
        let model = elbow_with(options, [0.0; 3])?;
        let c = model.coordinates;
        let slides = c.radius_slides.ok_or("no radius slides")?;
        let started = Instant::now();
        let held = at_flexion(&model, 90.0);
        let Some(at_rest) = balance(&model, &held, &slides, &Loads::default())? else {
            println!("biewener2019 {state}: no rest pose of the radius on the ulna");
            continue;
        };
        let before = radial_head_at(&model, &at_rest.q)?;
        let mut shown = Vec::new();
        for (name, direction, measured) in [
            ("anterior", anterior, "1.5 SD 1.08 intact, 1.8 SD 1.7 cut"),
            ("lateral", lateral, "0.7 SD 1.28 intact, 4.1 SD 2.7 cut"),
            (
                "posterior",
                -anterior,
                "1.6 SD 1.57 intact, 13.9 SD 4.05 cut",
            ),
        ] {
            let loads = Loads {
                body_forces: vec![BodyForce {
                    body: model.definition.radius.clone(),
                    at: radial_head_point(&model.definition),
                    force: direction * 40.0,
                    follows: true,
                }],
                ..Loads::default()
            };
            shown.push(match balance(&model, &at_rest.q, &slides, &loads)? {
                Some(found) => {
                    let moved = radial_head_at(&model, &found.q)? - before;
                    let along = forearm_direction(&model, &found.q, &direction)?;
                    format!(
                        "{name} {:.2} mm (total {:.2} mm; biewener2019 {measured} mm)",
                        1e3 * moved.dot(&along),
                        1e3 * moved.norm()
                    )
                }
                None => format!("{name}: no balance (biewener2019 {measured} mm)"),
            });
        }
        println!(
            "biewener2019 {state}, 40 N on the radial head: {} [{:.0} s]",
            shown.join("; "),
            started.elapsed().as_secs_f64()
        );
    }
    Ok(())
}

#[test]
#[ignore = "long (modelling round M-B): run with --ignored --nocapture; MODELS=lines,bodies, STATES=intact,cut and ANGLES=0,30,60,90 pick the parts run; the outputs are logged in models/arm/ligament-solid-report.md"]
fn posterior_drawer_of_the_radial_head_against_edwards() -> TestResult {
    // edwards2018 (read in full): 8 fresh-frozen elbows, forearm supinated,
    // 50 N pulling the radial head posteriorly: 1.05, 1.12, 0.97 and 1.47 mm
    // (SD 1.05-1.23) at 0, 30, 60 and 90°, intact; 3.8, 8.42, 9.21 and
    // 7.73 mm after the lateral collateral ligament complex was cut. Here:
    // the whole elbow free (radius hinged to the ulna), 50 N on the middle
    // of the radial head's dish, posterior in the forearm's frame; the
    // head's displacement from rest along that direction.
    let (_, definition) = definitions()?;
    let anterior = nalgebra::Vector3::from(definition.joints[0].axis).normalize();
    let measured = [
        (0.0, 1.05, 3.8),
        (30.0, 1.12, 8.42),
        (60.0, 0.97, 9.21),
        (90.0, 1.47, 7.73),
    ];
    for solid in [false, true] {
        if !common::wanted("MODELS", label(solid).trim()) {
            continue;
        }
        for (state, key) in [("intact", "intact"), ("lateral complex cut", "cut")] {
            if !common::wanted("STATES", key) {
                continue;
            }
            let cut: &[&str] = if key == "cut" { &["lcl"] } else { &[] };
            let model = elbow(solid, cut)?;
            let c = model.coordinates;
            for (angle, intact, after) in measured {
                if !common::wanted("ANGLES", &format!("{angle:.0}")) {
                    continue;
                }
                let started = Instant::now();
                let Ok(at_rest) = rest(&model, angle) else {
                    println!("{} {state}, {angle:.0}°: no rest pose", label(solid));
                    continue;
                };
                let loads = Loads {
                    body_forces: vec![BodyForce {
                        body: model.definition.radius.clone(),
                        at: radial_head_point(&model.definition),
                        force: -anterior * 50.0,
                        follows: true,
                    }],
                    ..Loads::default()
                };
                let shown = match balance(&model, &at_rest, &c.free(), &loads)? {
                    Some(found) => {
                        let moved =
                            radial_head_at(&model, &found.q)? - radial_head_at(&model, &at_rest)?;
                        let along = forearm_direction(&model, &found.q, &-anterior)?;
                        format!(
                            "radial head {:.2} mm posterior (total {:.2} mm)",
                            1e3 * moved.dot(&along),
                            1e3 * moved.norm()
                        )
                    }
                    None => "no balance".into(),
                };
                println!(
                    "{} {state}, {angle:.0}°, 50 N posterior on the radial head: {shown} (edwards2018 intact {intact:.2} SD 1.05-1.23, complex cut {after:.2} SD 1.6-3.2 mm) [{:.0} s]",
                    label(solid),
                    started.elapsed().as_secs_f64()
                );
            }
        }
    }
    Ok(())
}

/// The varus moment (N·m, varus positive) of gravity on the arm about the
/// valgus coordinate in pose `q`, by differences of its potential energy.
fn gravity_varus_moment(model: &RealElbow, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    let skeleton = model.arm.model.skeleton();
    let step = 1e-6;
    let mut up = q.clone();
    let mut down = q.clone();
    up[model.coordinates.valgus] += step;
    down[model.coordinates.valgus] -= step;
    // The generalised force along valgus is -dV/dq; varus is its opposite.
    Ok((skeleton.potential_energy(&up)? - skeleton.potential_energy(&down)?) / (2.0 * step))
}

#[test]
#[ignore = "long (modelling round M-B): run with --ignored --nocapture; MODELS=lines,bodies and ANGLES=30,60,90,120 pick the parts run; the outputs are logged in models/arm/ligament-solid-report.md"]
fn intact_varus_under_small_loads_against_wilps_and_arrigoni() -> TestResult {
    // wilps2025 (read in full): six muscle-loaded cadaver elbows (1 M,
    // 5 F) opened 0.8, 0.9, 1.1 and 1.6° more in varus at 30, 60, 90 and
    // 120° with the arm abducted 90° (the forearm's weight acting in varus)
    // than with the arm at the side; the torque is not stated. Here: the
    // intact elbow's rest pose without gravity and with the gravity-varus
    // load of the model's own forearm and hand (gravity along the flexion
    // axis, towards the medial side); the difference in the valgus
    // coordinate, and the moment that load makes.
    //
    // arrigoni2021b (read in full): nine intact elbows (76.7 y) at 60°,
    // forearm neutral, under gravity: the radiocapitellar joint-line
    // distance 2.13 (SD 0.46) mm, and 3.11 (SD 0.45) mm with 0.5 kg at the
    // hand (varus). Here: the same gravity-varus pose at 60°, then 0.5 kg
    // more at the hand's centre of mass; the change in the smallest gap
    // between the radial head's and the capitellum's cartilage (the forearm
    // is supinated as in the atlas, not neutral).
    let (_, definition) = definitions()?;
    let gravity = gravity_varus(&definition);
    let measured = [(30.0, 0.8), (60.0, 0.9), (90.0, 1.1), (120.0, 1.6)];
    let (arm, _) = definitions()?;
    let hand = arm
        .bodies
        .iter()
        .find(|body| body.name == "hand")
        .ok_or("no hand")?;
    let hand_centre = nalgebra::Vector3::from(hand.centre_of_mass);
    for solid in [false, true] {
        if !common::wanted("MODELS", label(solid).trim()) {
            continue;
        }
        let options = |()| -> Result<ElbowOptions, Box<dyn Error>> {
            Ok(if solid {
                solid_options(&[], false)?
            } else {
                ElbowOptions {
                    cartilage: chosen_cartilage()?,
                    ..ElbowOptions::cadaver()
                }
            })
        };
        let unloaded = elbow_with(options(())?, [0.0; 3])?;
        let weighted = elbow_with(options(())?, gravity)?;
        let c = weighted.coordinates;
        for (angle, added) in measured {
            if !common::wanted("ANGLES", &format!("{angle:.0}")) {
                continue;
            }
            let started = Instant::now();
            let Ok(at_rest) = rest(&unloaded, angle) else {
                println!("{} {angle:.0}°: no rest pose", label(solid));
                continue;
            };
            let Some(under) = balance(&weighted, &at_rest, &c.free(), &Loads::default())? else {
                println!(
                    "{} {angle:.0}°: no balance under the forearm's weight",
                    label(solid)
                );
                continue;
            };
            let gap = |q: &DVector<f64>| -> Result<f64, Box<dyn Error>> {
                Ok(weighted
                    .state(q)?
                    .humeroradial
                    .ok_or("no radial head")?
                    .smallest_gap)
            };
            let mut text = format!(
                "{} {angle:.0}°, the forearm's weight in varus ({:.2} N·m): varus {:+.2}° beyond rest (wilps2025 {added:.1}° more than at the side), radiocapitellar gap {:.2} → {:.2} mm",
                label(solid),
                gravity_varus_moment(&weighted, &under.q)?,
                -(under.q[c.valgus] - at_rest[c.valgus]).to_degrees(),
                1e3 * gap(&at_rest)?,
                1e3 * gap(&under.q)?
            );
            if angle == 60.0 {
                let loads = Loads {
                    body_forces: vec![BodyForce {
                        body: "hand".into(),
                        at: hand_centre,
                        force: nalgebra::Vector3::from(gravity) * 0.5,
                        follows: false,
                    }],
                    ..Loads::default()
                };
                text.push_str(&match balance(&weighted, &under.q, &c.free(), &loads)? {
                    Some(found) => {
                        format!(
                            "; with 0.5 kg at the hand ({:.2} N·m in all): varus {:+.2}° more, gap {:.2} → {:.2} mm, widened {:.2} mm (arrigoni2021b 2.13 SD 0.46 → 3.11 SD 0.45 mm, +0.98)",
                            gravity_varus_moment(&weighted, &found.q)?
                                + hand_varus_moment(&weighted, &found.q, &hand_centre, &gravity)?,
                            -(found.q[c.valgus] - under.q[c.valgus]).to_degrees(),
                            1e3 * gap(&under.q)?,
                            1e3 * gap(&found.q)?,
                            1e3 * (gap(&found.q)? - gap(&under.q)?)
                        )
                    }
                    None => "; with 0.5 kg at the hand: no balance".into(),
                });
            }
            println!("{text} [{:.0} s]", started.elapsed().as_secs_f64());
        }
    }
    Ok(())
}

/// The varus moment (N·m) of 0.5 kg hung at the hand's centre of mass
/// under `gravity`, about the valgus coordinate in pose `q`.
fn hand_varus_moment(
    model: &RealElbow,
    q: &DVector<f64>,
    hand_centre: &nalgebra::Vector3<f64>,
    gravity: &[f64; 3],
) -> Result<f64, Box<dyn Error>> {
    let skeleton = model.arm.model.skeleton();
    let hand = model.arm.body("hand").ok_or("no hand")?;
    let at = |q: &DVector<f64>| -> Result<nalgebra::Vector3<f64>, Box<dyn Error>> {
        Ok(model
            .arm
            .carried(hand, hand_centre, &skeleton.kinematics(q)?)?)
    };
    let step = 1e-6;
    let mut up = q.clone();
    let mut down = q.clone();
    up[model.coordinates.valgus] += step;
    down[model.coordinates.valgus] -= step;
    let weight = nalgebra::Vector3::from(*gravity) * 0.5;
    // Work of the weight per radian of valgus is its generalised force; the
    // varus moment is its opposite.
    Ok(-(weight.dot(&(at(&up)? - at(&down)?)) / (2.0 * step)))
}

/// Gravity along the elbow's flexion axis, towards the medial side: the
/// humerus held with its epicondylar axis vertical, lateral side up, and
/// the forearm free under its own weight (the gravity varus test).
fn gravity_varus(elbow: &ElbowDefinition) -> [f64; 3] {
    let axis = nalgebra::Vector3::from(elbow.joints[3].axis).normalize();
    let g = -9.80665 * axis;
    [g.x, g.y, g.z]
}

#[test]
#[ignore = "long (round 2): run with --ignored --nocapture; GRAVITY_ONLY=0,2 picks models; the outputs are logged in models/arm/ligament-solid-report.md"]
fn gravity_varus_against_bauer_and_kwak() -> TestResult {
    // bauer2026: humerus fixed with its epicondylar axis vertical, forearm
    // supinated and free under gravity; releasing the lateral ulnar and
    // radial collateral ligaments (annular ligament and capsule kept)
    // turned the ulna 6.36° (95 % CI 5.72-7.01) further into external
    // rotation over 40-60° of flexion. kwak2021 (forearm pronated; here
    // supinated, a proxy): cutting the whole lateral complex (with the
    // annular ligament) widened the radiocapitellar joint by 4 mm (2-5) at
    // 30° and 2 mm (2-3) at 90°.
    let (_, definition) = definitions()?;
    let gravity = gravity_varus(&definition);
    let angles = [30.0, 45.0, 60.0, 90.0];
    let models: Vec<(&str, bool, Vec<&str>)> = vec![
        ("lines", false, vec![]),
        ("lines", false, vec!["lcl"]),
        ("bodies", true, vec![]),
        ("bodies", true, vec!["lcl"]),
        ("bodies", true, vec!["lcl", "annular"]),
    ];
    let only = std::env::var("GRAVITY_ONLY").ok();
    for (index, (name, solid, cut)) in models.iter().enumerate() {
        if only
            .as_ref()
            .is_some_and(|only| !only.split(',').any(|s| s == index.to_string()))
        {
            continue;
        }
        let options = if *solid {
            solid_options(cut, false)?
        } else {
            ElbowOptions {
                cut: cut.iter().map(|s| s.to_string()).collect(),
                cartilage: chosen_cartilage()?,
                ..ElbowOptions::cadaver()
            }
        };
        let model = elbow_with(options, gravity)?;
        let c = model.coordinates;
        let started = Instant::now();
        let mut q = at_flexion(&model, 0.0);
        let mut last = 0.0;
        for angle in angles {
            // Reached from the last angle in steps of at most 15°.
            let steps = ((angle - last) / 15.0_f64).ceil().max(1.0) as usize;
            let mut held = true;
            for step in 1..=steps {
                q[c.flexion] = (last + (angle - last) * step as f64 / steps as f64).to_radians();
                match balance(&model, &q, &c.free(), &Loads::default())? {
                    Some(found) => q = found.q,
                    None => {
                        held = false;
                        break;
                    }
                }
            }
            last = angle;
            if !held {
                println!("{name} cut {cut:?}, {angle:.0}°: no balance under gravity varus");
                break;
            }
            let state = model.state(&q)?;
            println!(
                "{name} cut {cut:?}, {angle:.0}°: varus {:.2}°, axial {:+.2}° (external negative), radiocapitellar gap {:.2} mm, slides {:+.2} {:+.2} {:+.2} mm [{:.0} s]",
                -q[c.valgus].to_degrees(),
                q[c.axial].to_degrees(),
                1e3 * state.humeroradial.ok_or("no radial head")?.smallest_gap,
                1e3 * q[c.slides[0]],
                1e3 * q[c.slides[1]],
                1e3 * q[c.slides[2]],
                started.elapsed().as_secs_f64()
            );
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Round 2, step 3: the capsule.

#[test]
fn the_capsule_is_two_sheets_of_the_measured_thickness_tied_where_it_meets_the_ligaments(
) -> TestResult {
    let definition = LigamentSolidsDefinition::atlas()?;
    for (name, thickness) in [("capsule_anterior", 1.3), ("capsule_posterior", 2.5)] {
        let sheet = definition.structure(name).ok_or("no sheet")?;
        let matrix = sheet.matrix.ok_or("the capsule has no matrix of its own")?;
        let facts = &sheet.facts;
        println!(
            "{name}: {} × {} × {} bricks, {:.2} mm thick, {:.0} mm³; middle meridian {:.1} mm as laid; C1 {:.3} MPa; {} nodes bound, {} kept out of bones",
            facts.divisions[0],
            facts.divisions[1],
            facts.divisions[2],
            1e3 * facts.thickness,
            1e9 * facts.volume,
            1e3 * facts.free_length,
            1e-6 * matrix.c1,
            sheet.bound.len(),
            sheet.contacts.iter().map(|c| c.nodes.len()).sum::<usize>()
        );
        assert!((facts.thickness * 1e3 - thickness).abs() < 1e-9);
        assert!(facts.divisions[2] >= 2);
        // The glenohumeral capsule's mean modulus (moore2010): round 3 puts
        // it in the linear region of a fabric's fibres (C5 times the
        // fabric's factor) in a soft matrix; round 2 had E = 6 C1.
        match sheet.fabric {
            Some(fabric) => {
                let c5 = definition.law.c5 * fabric.fibre_scale;
                println!(
                    "{name}: a fabric, fibres' linear-region modulus {:.2} MPa, matrix C1 {:.3} MPa",
                    c5 * 1e-6,
                    matrix.c1 * 1e-6
                );
                assert!((c5 * 1e-6 - 2.97).abs() < 1e-3);
                assert!(matrix.c1 < 0.05 * 2.97e6 / 6.0);
            }
            None => assert!((6.0 * matrix.c1 * 1e-6 - 2.97).abs() < 1e-6),
        }
    }
    let into = |from: &str, sheet: &str| {
        definition
            .ties
            .iter()
            .filter(|tie| tie.from.starts_with(from) && tie.into == sheet)
            .count()
    };
    println!(
        "ties: anterior sheet into the annular ligament {}, anterior bundle into the anterior sheet {}, posterior bundle into the posterior sheet {}",
        definition
            .ties
            .iter()
            .filter(|tie| tie.from == "capsule_anterior" && tie.into == "annular")
            .count(),
        into("mcl_anterior_bundle", "capsule_anterior"),
        into("mcl_posterior_bundle", "capsule_posterior")
    );
    assert!(into("capsule_anterior", "annular") > 0);
    Ok(())
}

#[test]
#[ignore = "long (round 2, step 3): run with --ignored --nocapture; the outputs are logged in models/arm/ligament-solid-report.md"]
fn cutting_the_capsule_against_nielsen() -> TestResult {
    // nielsen1999 (abstract): in 7 cadaveric elbows with the collateral
    // ligaments intact, cutting the anterior and then the posterior capsule
    // changed no laxity. Here: valgus and varus under 2 N·m at 30° and 90°,
    // with the capsule and with both sheets cut.
    let which = std::env::var("CAPSULE_CUT").ok();
    for cut in [false, true] {
        if which.as_deref().is_some_and(|w| (w == "1") != cut) {
            continue;
        }
        let names: &[&str] = if cut { &["capsule"] } else { &[] };
        let model = elbow_with(solid_options(names, false)?, [0.0; 3])?;
        let c = model.coordinates;
        for angle in [30.0, 90.0] {
            // ANGLES=30,90 picks the angles run.
            if !common::wanted("ANGLES", &format!("{angle:.0}")) {
                continue;
            }
            let started = Instant::now();
            let Ok(at_rest) = rest(&model, angle) else {
                println!("capsule cut {cut}, {angle:.0}°: no rest pose");
                continue;
            };
            let mut shown = Vec::new();
            for (name, moment) in [("valgus", 2.0), ("varus", -2.0)] {
                let loads = Loads {
                    coordinate_forces: vec![(c.valgus, moment)],
                    ..Loads::default()
                };
                shown.push(match balance(&model, &at_rest, &c.free(), &loads)? {
                    Some(found) => format!(
                        "{name} {:.2}°",
                        (found.q[c.valgus] - at_rest[c.valgus]).to_degrees().abs()
                    ),
                    None => format!("{name}: no balance"),
                });
            }
            let mut capsule = String::new();
            if let (Some(tissue), Some(solids)) =
                (model.solid_state(&at_rest)?, &model.solid_ligaments)
            {
                let humerus = model.arm.body("humerus").ok_or("no humerus")?.link;
                for (body, forces) in solids.bodies().iter().zip(&tissue.binding_forces) {
                    if body.name.starts_with("capsule") {
                        capsule.push_str(&format!(
                            "; at rest {} pulls {:.1} N on the humerus",
                            body.name,
                            forces[humerus].norm()
                        ));
                    }
                }
            }
            println!(
                "capsule cut {cut}, {angle:.0}°, 2 N·m: {}{capsule} [{:.0} s]",
                shown.join(", "),
                started.elapsed().as_secs_f64()
            );
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Round 3, step 1: where the valgus stiffness at 90° comes from.

/// An element's name, its joint force on one coordinate, and a note.
type Share = (String, f64, String);

/// The joint force on coordinate `coordinate` of every element of the elbow
/// in pose `q` (each ligament body through its bindings and contacts, each
/// line bundle, each pair of joint surfaces), with a note on each: the
/// contact's force, area and peak pressure, or a body's pull on the
/// humerus, ulna and radius.
fn shares_of_the_valgus_moment(
    model: &RealElbow,
    q: &DVector<f64>,
    coordinate: usize,
) -> Result<Vec<Share>, Box<dyn Error>> {
    use biomech::joint::{ForceElement, SkeletonState};
    let skeleton = model.arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let state = SkeletonState {
        skeleton,
        q,
        kinematics: &kinematics,
        motion: None,
    };
    let mut shares = Vec::new();
    let mut pairs = vec![model.humeroulnar.clone()];
    pairs.extend(model.humeroradial.iter().cloned());
    pairs.extend(model.radioulnar.iter().cloned());
    for pair in pairs {
        let mut forces = vec![nalgebra::Vector6::zeros(); skeleton.link_count()];
        pair.apply(&state, &mut forces)?;
        let joint = skeleton.generalized_force(q, &forces)?;
        let contact = pair.state(&state)?;
        shares.push((
            pair.name.clone(),
            joint[coordinate],
            format!(
                "{:.1} N, area {:.0} mm², peak {:.2} MPa",
                contact.force_on_surface.norm(),
                1e6 * contact.area,
                1e-6 * contact.peak_pressure
            ),
        ));
    }
    for line in &model.ligaments {
        let mut forces = vec![nalgebra::Vector6::zeros(); skeleton.link_count()];
        line.apply(&state, &mut forces)?;
        let joint = skeleton.generalized_force(q, &forces)?;
        shares.push((
            line.name.clone(),
            joint[coordinate],
            format!("{:.1} N", line.state(&state)?.tension),
        ));
    }
    if let (Some(tissue), Some(solids)) = (model.solid_state(q)?, &model.solid_ligaments) {
        let link = |name: &str| model.arm.body(name).map(|b| b.link).ok_or("no bone");
        let (humerus, ulna, radius) = (link("humerus")?, link("ulna")?, link("radius")?);
        for (index, body) in solids.bodies().iter().enumerate() {
            let joint = skeleton.generalized_force(q, &tissue.wrenches[index])?;
            let pulls = &tissue.binding_forces[index];
            let pressed: f64 = tissue.contact_forces[index].iter().map(|f| f.norm()).sum();
            shares.push((
                body.name.clone(),
                joint[coordinate],
                format!(
                    "pulls humerus {:.1} N, ulna {:.1} N, radius {:.1} N; presses bones {:.1} N",
                    pulls[humerus].norm(),
                    pulls[ulna].norm(),
                    pulls[radius].norm(),
                    pressed
                ),
            ));
        }
    }
    Ok(shares)
}

/// A variant of the elbow for the diagnosis, from comma-separated tokens:
/// `lines` (the line model), `cut=name` (bodies or bundles left out), and
/// `lucl_laid` (the lateral ulnar collateral ligament stress-free as laid),
/// `c1=factor` (the ligaments' matrix scaled, a sensitivity), and
/// `newton_iterations=n` and `newton_tolerance=newtons` (the tissue search's
/// limits; modelling round M-B).
fn diagnosis_model(tokens: &str) -> Result<RealElbow, Box<dyn Error>> {
    let mut cut = Vec::new();
    let mut lines = false;
    let mut definition = chosen_definition()?;
    let mut solid_options = LigamentSolidOptions::default();
    for token in tokens.split(',').filter(|t| !t.is_empty()) {
        if let Some(name) = token.strip_prefix("cut=") {
            cut.push(name.to_string());
        } else if let Some(factor) = token.strip_prefix("c1=") {
            // A sensitivity (round 4): the ligaments' shared knee-MCL matrix
            // (C1 and its bulk modulus, so that K = 100 C1 still) scaled;
            // the capsule keeps its own matrix.
            let factor: f64 = factor.parse()?;
            definition.law.c1 *= factor;
            definition.law.bulk_modulus *= factor;
        } else if let Some(count) = token.strip_prefix("newton_iterations=") {
            solid_options.settings.newton.max_iterations = count.parse()?;
        } else if let Some(force) = token.strip_prefix("newton_tolerance=") {
            solid_options.settings.newton.force_tolerance = force.parse()?;
        } else if token == "lines" {
            lines = true;
        } else if token == "lucl_laid" {
            let structure = definition
                .structures
                .iter_mut()
                .find(|s| s.name == "lcl_lateral_ulnar")
                .ok_or("no lateral ulnar collateral ligament")?;
            for band in &mut structure.bands {
                band.reference_stretch = 1.0;
            }
        } else {
            return Err(format!("unknown token `{token}`").into());
        }
    }
    let options = ElbowOptions {
        cut,
        ligaments: if lines {
            LigamentModel::Lines
        } else {
            LigamentModel::Solids {
                definition: Box::new(definition),
                options: solid_options,
            }
        },
        cartilage: chosen_cartilage()?,
        ..ElbowOptions::cadaver()
    };
    elbow_with(options, [0.0; 3])
}

#[test]
#[ignore = "diagnostic (round 3, step 1): run with --ignored --nocapture; DIAG_MODEL=tokens (see diagnosis_model), DIAG_ANGLE=90"]
fn diagnose_the_valgus_stiffness_at_90_degrees() -> TestResult {
    let tokens = std::env::var("DIAG_MODEL").unwrap_or_default();
    let angle: f64 = std::env::var("DIAG_ANGLE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(90.0);
    let model = diagnosis_model(&tokens)?;
    let c = model.coordinates;
    let started = Instant::now();
    let at_rest = rest(&model, angle)?;
    let show = |title: &str, q: &DVector<f64>| -> Result<Vec<(String, f64)>, Box<dyn Error>> {
        let shares = shares_of_the_valgus_moment(&model, q, c.valgus)?;
        println!(
            "[{tokens}] {angle:.0}°, {title} [{:.0} s]: valgus {:+.2}°, slides {:+.2} {:+.2} {:+.2} mm, axial {:+.2}°",
            started.elapsed().as_secs_f64(),
            (q[c.valgus] - at_rest[c.valgus]).to_degrees(),
            1e3 * q[c.slides[0]],
            1e3 * q[c.slides[1]],
            1e3 * q[c.slides[2]],
            q[c.axial].to_degrees()
        );
        for (name, moment, text) in &shares {
            println!("    {name}: valgus moment {moment:+.3} N·m; {text}");
        }
        Ok(shares.into_iter().map(|(n, m, _)| (n, m)).collect())
    };
    let at = show("rest", &at_rest)?;
    let loads = Loads {
        coordinate_forces: vec![(c.valgus, 2.0)],
        ..Loads::default()
    };
    let pushed = balance(&model, &at_rest, &c.free(), &loads)?.ok_or("no balance under 2 N·m")?;
    let under = show("2 N·m valgus", &pushed.q)?;
    let turned = (pushed.q[c.valgus] - at_rest[c.valgus]).to_degrees();
    for ((name, before), (_, after)) in at.iter().zip(&under) {
        println!(
            "    {name}: takes {:+.3} N·m of the 2 N·m ({:+.3} N·m/°)",
            -(after - before),
            -(after - before) / turned
        );
    }
    let free: Vec<usize> = c.free().into_iter().filter(|i| *i != c.valgus).collect();
    let mut q = at_rest.clone();
    q[c.valgus] = at_rest[c.valgus] + 5.0_f64.to_radians();
    let held = balance(&model, &q, &free, &Loads::default())?.ok_or("no balance at 5°")?;
    println!(
        "[{tokens}] held at 5°: {:.2} N·m",
        -held.net_force[c.valgus]
    );
    let _ = show("held 5° valgus", &held.q)?;
    Ok(())
}

#[test]
#[ignore = "diagnostic (round 3, step 1): run with --ignored --nocapture; BAND=name, BAND_ARC=0,100"]
fn measure_a_band_stretch_along_its_own_path_on_the_hinge() -> TestResult {
    // One body alone, every fibre stress-free as laid (reference stretch
    // one), carried on the hinge over the arc: the mean fibre stretch of
    // each column at each angle, and its largest. A column made just taut
    // where its own path is longest has reference stretch one over that.
    let name = std::env::var("BAND").unwrap_or_else(|_| "mcl_posterior_bundle".into());
    let arc: Vec<f64> = std::env::var("BAND_ARC")
        .map(|v| v.split(',').filter_map(|s| s.parse().ok()).collect())
        .unwrap_or_else(|_| vec![0.0, 100.0]);
    let definition = chosen_definition()?;
    let structure = definition.structure(&name).ok_or("no such body")?.clone();
    let others: Vec<String> = definition
        .structures
        .iter()
        .filter(|s| s.name != name)
        .map(|s| s.name.clone())
        .collect();
    let (mut arm, elbow_definition) = definitions()?;
    arm.gravity = [0.0; 3];
    let options = ElbowOptions {
        ligaments: LigamentModel::Solids {
            definition: Box::new(definition),
            options: LigamentSolidOptions {
                cut: others,
                reference_strain_factor: 0.0,
                ..LigamentSolidOptions::default()
            },
        },
        ..ElbowOptions::cadaver()
    };
    let model = RealElbow::assemble(
        arm.holding(&HELD),
        elbow_definition,
        Tendon::Rigid,
        &options,
    )?;
    let c = model.coordinates;
    let mut q = model.arm.reference_pose();
    let mut largest = vec![(0.0_f64, 0.0_f64); structure.bands.len()];
    let mut angle = arc[0];
    while angle <= arc[1] + 1e-9 {
        q[c.flexion] = angle.to_radians();
        let state = model.solid_state(&q)?.ok_or("no bodies")?;
        let stretches = structure.fibre_stretches(&state.positions[0])?;
        let mut sums = vec![(0.0, 0.0); structure.bands.len()];
        for (element, points) in structure.elements.iter().zip(&stretches) {
            for stretch in points {
                sums[element.band].0 += stretch;
                sums[element.band].1 += 1.0;
            }
        }
        let means: Vec<f64> = sums.iter().map(|(s, n)| s / n).collect();
        for (band, mean) in means.iter().enumerate() {
            if *mean > largest[band].0 {
                largest[band] = (*mean, angle);
            }
        }
        println!(
            "{name} {angle:5.1}°: mean fibre stretch by column {}",
            means
                .iter()
                .map(|m| format!("{m:.4}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        angle += 5.0;
    }
    println!(
        "{name}: largest {}; just taut there: reference stretch {} (built {})",
        largest
            .iter()
            .map(|(m, a)| format!("{m:.4} at {a:.0}°"))
            .collect::<Vec<_>>()
            .join(", "),
        largest
            .iter()
            .map(|(m, _)| format!("{:.4}", 1.0 / m))
            .collect::<Vec<_>>()
            .join(", "),
        structure
            .bands
            .iter()
            .map(|b| format!("{:.4}", b.reference_stretch))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}
