//! The explicit and the implicit adaptive integrators on the same stiff
//! problem: the Arm26 forearm (wrap-free variant, shoulder held) lifting a
//! 2 kg load on stretchy tendons, the run OpenSim's table
//! `f_forward_f6_compliant_tendon_load_2kg.csv` records.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::collections::HashMap;
use std::error::Error;

use biomech::integrate::{dopri5, tr_bdf2, Tolerance};
use biomech::model::{Model, ModelError, Tendon};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use common::{facts, link_specs, muscles, number, rows, skeleton, TestResult};
use nalgebra::{DVector, Matrix3, Vector3};

const MODEL: &str = "arm26-nowrap";
const TABLE: &str = "f_forward_f6_compliant_tendon_load_2kg.csv";
/// Error each integrator is allowed in one step, absolute and relative: the
/// usual allowance, and a hundredth of it.
const TOLERANCE: f64 = 1e-6;
const TIGHT: f64 = 1e-8;

/// What one integration of the lift cost and where it ended.
struct Run {
    steps: usize,
    evaluations: usize,
    /// Elbow angle at the end, in radians.
    angle: f64,
}

/// The arm with the load welded to the forearm, every tendon stretching by
/// `tendon_strain` at its muscle's maximum isometric force.
fn loaded_arm(tendon_strain: f64) -> Result<Model, Box<dyn Error>> {
    let locked = HashMap::from([("r_shoulder_elev".to_string(), 0.0)]);
    let description = facts(MODEL)?;
    let built = skeleton(&description, &locked)?;
    let forearm = *built
        .link_of_body
        .get("r_ulna_radius_hand")
        .ok_or("no forearm link")?;
    let (mut specs, _, _) = link_specs(&description, &locked)?;
    specs.push(LinkSpec {
        name: "load".into(),
        parent: Some(forearm),
        joint: Joint::Fixed,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::new(0.0, -0.35, 0.0),
        mass: 2.0,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::zeros(),
    });
    let loaded = Multibody::new(&specs, *built.multibody.gravity())?;
    let mut units = muscles(&description, &built)?;
    for unit in &mut units {
        unit.parameters.tendon_strain_at_one_norm_force = tendon_strain;
    }
    Ok(Model::new(loaded, units, Tendon::Stretchy))
}

/// Integrates the table's run from its first row to its last time with both
/// integrators. Returns the explicit run, the implicit run and the elbow
/// angle the table ends at.
fn lift(tendon_strain: f64, allowed: f64) -> Result<(Run, Run, f64), Box<dyn Error>> {
    let arm = loaded_arm(tendon_strain)?;
    let samples = rows(MODEL, TABLE)?;
    let (first, last) = (&samples[0], &samples[samples.len() - 1]);
    let names: Vec<&str> = arm.muscles().iter().map(|m| m.name.as_str()).collect();
    let read = |row: &HashMap<String, String>, prefix: &str| -> Result<Vec<f64>, Box<dyn Error>> {
        names
            .iter()
            .map(|name| number(row, &format!("{prefix}_{name}")))
            .collect()
    };
    // The excitations are held constant through the run.
    let excitations = read(first, "excitation")?;
    assert_eq!(excitations, read(last, "excitation")?);
    let q = DVector::from_element(1, number(first, "r_elbow_flex_rad")?);
    let activations = read(first, "activation")?;
    // The table's tendon forces belong to the model's own tendons; a stiffer
    // tendon starts from its own balance at the same activations.
    let tendon_forces = if tendon_strain == 0.049 {
        read(first, "norm_tendon_force")?
    } else {
        arm.tendon_equilibrium(&q, &activations)?
    };
    let start = arm.pack(&q, &DVector::zeros(1), &activations, &tendon_forces)?;
    let end_time = number(last, "time_s")?;
    let tolerance = Tolerance {
        absolute: allowed,
        relative: allowed,
    };
    let mut runs = Vec::new();
    for implicit in [false, true] {
        let (mut steps, mut evaluations) = (0, 0);
        let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
            evaluations += 1;
            Ok(arm.evaluate(y, &excitations)?.derivative)
        };
        let mut observe = |_: f64, _: &DVector<f64>| steps += 1;
        let end = if implicit {
            tr_bdf2(
                &mut derivative,
                0.0,
                end_time,
                &start,
                tolerance,
                &mut observe,
            )?
            .0
        } else {
            dopri5(
                &mut derivative,
                0.0,
                end_time,
                &start,
                tolerance,
                &mut observe,
            )?
        };
        runs.push(Run {
            steps,
            evaluations,
            angle: end[0],
        });
    }
    let implicit = runs.pop().ok_or("no implicit run")?;
    let explicit = runs.pop().ok_or("no explicit run")?;
    Ok((explicit, implicit, number(last, "r_elbow_flex_rad")?))
}

#[test]
fn both_integrators_follow_opensim_and_the_implicit_one_takes_a_tenth_of_the_steps() -> TestResult {
    let (explicit, implicit, table) = lift(0.049, TOLERANCE)?;
    println!(
        "tendon strain 4.9 %: explicit {} steps, {} evaluations, {:.1e}° from OpenSim; \
         implicit {} steps, {} evaluations, {:.1e}° from OpenSim",
        explicit.steps,
        explicit.evaluations,
        (explicit.angle - table).abs().to_degrees(),
        implicit.steps,
        implicit.evaluations,
        (implicit.angle - table).abs().to_degrees(),
    );
    // Both end where OpenSim's run ends, 95.72°, each to within what its
    // order and the tolerance allow. Three resting extensors make the
    // equations stiff, so the explicit rule's step is held by stability and
    // its answer is far more accurate than was asked.
    assert!((table.to_degrees() - 95.72).abs() < 0.005);
    assert!((explicit.angle - table).abs().to_degrees() < 1e-4);
    assert!((implicit.angle - table).abs().to_degrees() < 0.01);
    assert!(
        explicit.steps > 8 * implicit.steps,
        "explicit {} steps, implicit {}",
        explicit.steps,
        implicit.steps
    );
    assert!(explicit.evaluations > 2 * implicit.evaluations);
    Ok(())
}

#[test]
fn a_stiffer_tendon_costs_the_explicit_integrator_steps_and_the_implicit_one_none() -> TestResult {
    let (explicit_own, implicit_own, _) = lift(0.049, TOLERANCE)?;
    let (explicit_stiff, implicit_stiff, _) = lift(0.01, TOLERANCE)?;
    println!(
        "tendon strain 1 %: explicit {} steps, {} evaluations; implicit {} steps, {} evaluations",
        explicit_stiff.steps,
        explicit_stiff.evaluations,
        implicit_stiff.steps,
        implicit_stiff.evaluations
    );
    // A tendon about five times as stiff: nearly five times the explicit steps.
    assert!(explicit_stiff.steps > 4 * explicit_own.steps);
    assert!(implicit_stiff.steps.abs_diff(implicit_own.steps) * 10 < implicit_own.steps);
    assert!(explicit_stiff.evaluations > 10 * implicit_stiff.evaluations);
    // The two rules still agree on the motion.
    assert!(
        (explicit_stiff.angle - implicit_stiff.angle)
            .abs()
            .to_degrees()
            < 0.01
    );
    Ok(())
}

#[test]
fn asked_for_a_hundredth_of_the_error_the_explicit_integrator_is_the_cheaper() -> TestResult {
    let (explicit, implicit, table) = lift(0.049, TIGHT)?;
    let (explicit_loose, implicit_loose, _) = lift(0.049, TOLERANCE)?;
    println!(
        "tolerance 1e-8: explicit {} steps, {} evaluations, {:.1e}° from OpenSim; \
         implicit {} steps, {} evaluations, {:.1e}° from OpenSim",
        explicit.steps,
        explicit.evaluations,
        (explicit.angle - table).abs().to_degrees(),
        implicit.steps,
        implicit.evaluations,
        (implicit.angle - table).abs().to_degrees(),
    );
    // The explicit rule's step is held by stability, so the tighter allowance
    // costs it almost nothing. The implicit rule is of order two with an
    // error estimate of order three: a hundredth of the error takes it about
    // the cube root of a hundred, 4.6, times the steps.
    assert!(explicit.steps < explicit_loose.steps + explicit_loose.steps / 10);
    let growth = implicit.steps as f64 / implicit_loose.steps as f64;
    assert!(
        (4.0..5.2).contains(&growth),
        "implicit steps grew {growth}-fold"
    );
    assert!(implicit.evaluations > explicit.evaluations);
    assert!((implicit.angle - table).abs().to_degrees() < 1e-3);
    assert!((explicit.angle - table).abs().to_degrees() < 1e-6);
    Ok(())
}
