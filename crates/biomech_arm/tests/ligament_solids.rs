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
use biomech_arm::ligament_solids::LigamentSolidOptions;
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
